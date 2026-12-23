use std::{
    collections::VecDeque,
    future::Future,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    pin::Pin,
    str::FromStr,
    sync::Arc,
    task::{Poll, ready},
    time::{Duration, Instant},
};

use axum_extra::headers::{Authorization, authorization::Credentials};
use bytes::Bytes;
use hickory_resolver::{Resolver, TokioResolver, net::NetError};
use http::{HeaderMap, HeaderValue, Method, StatusCode, Version};
use http_body_util::{BodyExt, Full};
use hyper::{Uri, ext::HeaderCaseMap};
use hyper_openssl::client::legacy::{HttpsConnector, MaybeHttpsStream};
use hyper_util::{
    client::{
        legacy::{
            Client,
            connect::{
                HttpConnector,
                dns::Name,
                proxy::{SocksV5, Tunnel},
            },
        },
        proxy::matcher::Matcher,
    },
    rt::{TokioExecutor, TokioIo},
};
use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use openssl::ssl::{SslConnector, SslConnectorBuilder, SslMethod, SslVerifyMode};
use serde::Serialize;
use thiserror::Error;
use tokio::{net::TcpStream, sync::OnceCell};
use tower::Service;

use crate::{
    cfg::{ProxyAddr, ProxyBypassCfg, ProxyConfig},
    core::types::CasePreservingHeaderMap,
};

const APPLICATION_JSON: HeaderValue = HeaderValue::from_static("application/json");
const STAR_SLASH_STAR: HeaderValue = HeaderValue::from_static("*/*");

#[derive(Debug, Error)]
pub enum Error {
    #[error("failure response: {0}")]
    FailureStatus(StatusCode),

    #[error("requests to this IP range are blocked (see the server configuration)")]
    BlockedIp,
    #[error("error resolving name: {0}")]
    Resolve(#[from] NetError),

    #[error("request timed out")]
    TimedOut,

    #[error("error forming request: {0}")]
    InvalidHttpRequest(http::Error),
    #[error("error making request: {0}")]
    FailedRequest(hyper_util::client::legacy::Error),
}

impl From<hyper_util::client::legacy::Error> for Error {
    fn from(e: hyper_util::client::legacy::Error) -> Self {
        let mut dyn_e = &e as &dyn std::error::Error;
        loop {
            if dyn_e
                .to_string()
                .contains("requests to this IP range are blocked")
            {
                return Error::BlockedIp;
            }

            match dyn_e.source() {
                Some(source) => dyn_e = source,
                None => return Error::FailedRequest(e),
            }
        }
    }
}

#[derive(Clone)]
pub struct WebhookClient {
    client: Client<SvixHttpsConnector, Full<Bytes>>,
    whitelist_nets: Arc<Vec<IpNet>>,
}

fn ssl_builder(disable_tls_verification: bool) -> SslConnectorBuilder {
    // Openssl is required here -- in practice, rustls does not support many
    // ciphers that we encounter on a regular basis:
    let mut ssl = SslConnector::builder(SslMethod::tls()).expect("SslConnector build failed");
    if disable_tls_verification {
        ssl.set_verify(SslVerifyMode::NONE);
    }
    ssl
}

#[derive(Debug)]
pub struct Response {
    pub status: StatusCode,
    pub version: Version,
    pub body: Bytes,
    pub headers: HeaderMap,
}

impl Response {
    pub fn status(&self) -> StatusCode {
        self.status
    }

    pub fn version(&self) -> http::Version {
        self.version
    }
}

impl TryFrom<Response> for http::Response<Bytes> {
    type Error = http::Error;

    fn try_from(value: Response) -> Result<Self, Self::Error> {
        let mut builder = http::Response::builder()
            .status(value.status)
            .version(value.version);
        // this is only None if the builder is in an error state
        if let Some(header_ref) = builder.headers_mut() {
            *header_ref = value.headers;
        }
        builder.body(value.body)
    }
}

/// Reads at most `limit` bytes of `body` and leaves the rest unread: only that much is ever stored.
async fn read_body_up_to<B>(body: B, limit: usize) -> Result<Bytes, B::Error>
where
    B: hyper::body::Body<Data = Bytes>,
{
    let mut body = std::pin::pin!(body);
    let mut buffer = bytes::BytesMut::new();

    while buffer.len() < limit {
        // NOTE: frame-size is capped to 16KB by default by hyper
        let Some(frame) = body.as_mut().frame().await else {
            break;
        };
        if let Ok(data) = frame?.into_data() {
            buffer.extend_from_slice(&data);
        }
    }

    buffer.truncate(limit);
    Ok(buffer.freeze())
}

impl WebhookClient {
    // if the request fails very quickly, automatically retry it once
    const INSTA_RETRY_BEFORE: Duration = Duration::from_secs(1);

    pub fn new(
        whitelist_nets: Option<Arc<Vec<IpNet>>>,
        whitelist_names: Option<Arc<Vec<String>>>,
        dangerous_disable_tls_verification: bool,
        proxy_config: Option<&ProxyConfig>,
    ) -> Self {
        let whitelist_nets = whitelist_nets.unwrap_or_else(|| Arc::new(Vec::new()));
        let whitelist_names = whitelist_names.unwrap_or_else(|| Arc::new(Vec::new()));

        let dns_resolver = NonLocalDnsResolver::new(whitelist_nets.clone(), whitelist_names);
        let mut http = HttpConnector::new_with_resolver(dns_resolver);
        http.enforce_http(false);

        if dangerous_disable_tls_verification {
            tracing::warn!("TLS certificate verification has been disabled by the configuration.");
        }
        let https = SvixHttpsConnector::new(http, proxy_config, dangerous_disable_tls_verification)
            .expect("SvixHttpsConnector build failed");

        let client = hyper_util::client::legacy::Client::builder(TokioExecutor::new())
            .http1_ignore_invalid_headers_in_responses(true)
            .http1_title_case_headers(true)
            .build(https);

        Self {
            client,
            whitelist_nets,
        }
    }

    #[tracing::instrument(skip_all, name = "webhook_client_execute", level = "trace")]
    pub async fn execute(
        &self,
        request: Request,
        max_resp_bytes: usize,
    ) -> Result<Response, Error> {
        if request.blocked_ip(&*self.whitelist_nets) {
            tracing::debug!(
                host = request.uri.host().map(tracing::field::display),
                "request to blocked address"
            );
            return Err(Error::BlockedIp);
        }
        tokio::time::timeout(
            request.timeout,
            self.send_request_with_retry_fetch_body(request, max_resp_bytes),
        )
        .await
        .map_err(|_| Error::TimedOut)
        .flatten()
    }

    async fn send_request_with_retry(
        &self,
        request: Request,
    ) -> Result<http::Response<hyper::body::Incoming>, Error> {
        let req: http::Request<_> = request.try_into()?;

        let start = Instant::now();
        let res = self.client.request(req.clone()).await.map_err(|e| e.into());

        let response = match &res {
            Err(Error::FailedRequest(e)) if start.elapsed() < Self::INSTA_RETRY_BEFORE => {
                tracing::info!("Insta-retrying: {e}");
                self.client.request(req).await?
            }
            _ => res?,
        };

        Ok(response)
    }

    async fn send_request_with_retry_fetch_body(
        &self,
        request: Request,
        max_resp_bytes: usize,
    ) -> Result<Response, Error> {
        let mut response = self.send_request_with_retry(request).await?;
        let status = response.status();
        let version = response.version();
        let headers = std::mem::take(response.headers_mut());

        let body = read_body_up_to(response.into_body(), max_resp_bytes)
            .await
            .unwrap_or_else(|err| format!("Error reading response body: {err}").into());

        Ok(Response {
            status,
            body,
            headers,
            version,
        })
    }
}

#[derive(Clone)]
pub struct Request {
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    header_names: Option<HeaderCaseMap>,
    body: Option<Bytes>,
    timeout: Duration,
    version: Version,
}

impl Request {
    pub fn blocked_ip<'a>(&self, whitelisted_subnets: impl IntoIterator<Item = &'a IpNet>) -> bool {
        let Some(auth) = self.uri.authority() else {
            return false;
        };

        let host = auth.host();
        // the host may be an IP address surrounded by "[" and "]"
        let host = host
            .strip_prefix('[')
            .and_then(|r| r.strip_suffix(']'))
            .unwrap_or(host);

        // if it's IPv6, the host may have a % followed by a scope identifier
        let host = host.split_once('%').map(|(i, _)| i).unwrap_or(host);

        let Ok(ip) = host.parse::<IpAddr>() else {
            return false;
        };

        !is_allowed(ip)
            && !whitelisted_subnets
                .into_iter()
                .any(|subnet| subnet.contains(&ip))
    }
}

impl TryFrom<Request> for http::Request<Full<Bytes>> {
    type Error = Error;

    fn try_from(value: Request) -> Result<Self, Self::Error> {
        let body = value.body.map(Full::new).unwrap_or_default();

        let mut req = hyper::Request::builder()
            .method(value.method)
            .uri(value.uri)
            .version(value.version)
            .body(body)
            .map_err(Error::InvalidHttpRequest)?;

        *req.headers_mut() = value.headers;

        if let Some(header_names) = value.header_names {
            req.extensions_mut().insert(header_names);
        }

        Ok(req)
    }
}

pub struct RequestBuilder {
    method: Option<Method>,
    uri: Option<Uri>,
    accept: Option<HeaderValue>,
    user_agent: Option<HeaderValue>,
    headers: Option<HeaderMap>,
    header_names: Option<HeaderCaseMap>,
    body: Option<Bytes>,
    version: Option<Version>,
    timeout: Duration,
    basic_auth: Option<Vec<u8>>,

    // Derived from body
    content_type: Option<HeaderValue>,
}

#[derive(Debug)]
pub struct RequestBuildError(pub Vec<BuildError>);

impl std::fmt::Display for RequestBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut iter = self.0.iter();

        f.write_str("Build failed")?;

        if let Some(first) = iter.next() {
            write!(f, ": {first}")?;

            for err in iter {
                write!(f, "; {err}")?;
            }
        }

        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum BuildError {
    #[error("uri missing")]
    UriMissing,
    #[error("version missing")]
    VersionMissing,
}

fn decode_or_log(s: &str) -> String {
    urlencoding::decode(s)
        .map(|x| x.into_owned())
        .unwrap_or_else(|_| {
            tracing::error!("URL decoding failed");
            s.to_owned()
        })
}

#[derive(Debug)]
/// A wrapper to unify the errors from the `uri` and `url` parsers
pub enum UriError {
    Uri(http::uri::InvalidUri),
    Url(url::ParseError),
}

impl std::error::Error for UriError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Uri(s) => s,
            Self::Url(s) => s,
        })
    }
}

impl std::fmt::Display for UriError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Uri(s) => s.fmt(f),
            Self::Url(s) => s.fmt(f),
        }
    }
}

#[cfg(test)]
impl Default for RequestBuilder {
    fn default() -> Self {
        Self::new(Duration::from_secs(60))
    }
}

impl RequestBuilder {
    pub fn new(timeout: Duration) -> Self {
        Self {
            method: None,
            uri: None,
            accept: None,
            user_agent: None,
            headers: None,
            header_names: None,
            body: None,
            version: None,
            timeout,
            content_type: None,
            basic_auth: None,
        }
    }

    pub fn method(mut self, method: Method) -> Self {
        self.method = Some(method);
        self
    }

    pub fn uri(mut self, uri: url::Url) -> Result<Self, UriError> {
        let basic_auth = if uri.password().is_some() || !uri.username().is_empty() {
            let username = decode_or_log(uri.username());
            let password = uri.password().map(decode_or_log).unwrap_or_default();

            Some(
                Authorization::basic(&username, &password)
                    .0
                    .encode()
                    .as_bytes()
                    .to_vec(),
            )
        } else {
            None
        };
        self.basic_auth = basic_auth;

        // the URL and URI errors aren't actually compatible, and some things valid in one
        // will not be valid in the other
        let uri = Uri::from_str(uri.as_str()).map_err(UriError::Uri)?;
        self.uri = Some(uri);
        Ok(self)
    }

    pub fn uri_str(self, uri: &str) -> Result<Self, UriError> {
        let uri = url::Url::from_str(uri).map_err(UriError::Url)?;
        self.uri(uri)
    }

    fn build_headers(
        headers: CasePreservingHeaderMap,
    ) -> (hyper::HeaderMap, hyper::ext::HeaderCaseMap) {
        let (hdr_map, case_sensitive_hdrs) = headers.into_maps();
        (hdr_map, case_sensitive_hdrs.into())
    }

    pub fn headers(mut self, headers: CasePreservingHeaderMap) -> Self {
        let (hdrs, case_map) = Self::build_headers(headers);
        self.headers = Some(hdrs);
        self.header_names = Some(case_map);
        self
    }

    pub fn body(mut self, body: impl Into<Bytes>, content_type: HeaderValue) -> Self {
        self.body = Some(body.into());
        self.content_type = Some(content_type);
        self
    }

    pub fn json_body<T: Serialize>(self, body: T) -> Result<Self, serde_json::Error> {
        let body = serde_json::to_vec(&body)?;
        Ok(self.body(body, APPLICATION_JSON))
    }

    pub fn version(mut self, version: Version) -> Self {
        self.version = Some(version);
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn user_agent(mut self, user_agent: HeaderValue) -> Self {
        self.user_agent = Some(user_agent);
        self
    }
}

impl RequestBuilder {
    fn validate(&self) -> Result<(), RequestBuildError> {
        let mut errs: Vec<BuildError> = Vec::new();
        if self.uri.is_none() {
            errs.push(BuildError::UriMissing);
        }
        if self.version.is_none() {
            errs.push(BuildError::VersionMissing);
        }

        if !errs.is_empty() {
            Err(RequestBuildError(errs))
        } else {
            Ok(())
        }
    }

    pub fn build(self) -> Result<Request, RequestBuildError> {
        self.validate()?;

        let custom_headers = self.headers.unwrap_or_default();

        let uri = self.uri.unwrap();
        let authority = uri.authority().expect("Missing authority");
        let host = match authority.port() {
            Some(port) => HeaderValue::from_str(&format!("{}:{port}", authority.host())),
            None => HeaderValue::from_str(authority.host()),
        }
        .unwrap();

        let mut headers = HeaderMap::with_capacity(3 + custom_headers.len());

        // Ensure that host header is first -- even though this is technically
        // not required by HTTP spec, some clients fail if it's not first:
        headers.insert(http::header::HOST, host);
        headers.insert(http::header::ACCEPT, self.accept.unwrap_or(STAR_SLASH_STAR));
        headers.insert(
            http::header::CONTENT_TYPE,
            self.content_type.unwrap_or(APPLICATION_JSON),
        );

        if let Some(user_agent) = self.user_agent {
            headers.insert(http::header::USER_AGENT, user_agent);
        }

        headers.extend(custom_headers);

        if let Some(auth_header) = self.basic_auth {
            if !headers.contains_key(http::header::AUTHORIZATION) {
                headers.insert(
                    http::header::AUTHORIZATION,
                    HeaderValue::from_bytes(&auth_header).unwrap(),
                );
            }
        }

        Ok(Request {
            method: self.method.unwrap_or(Method::POST),
            uri,
            headers,
            header_names: self.header_names,
            body: self.body,
            timeout: self.timeout,
            version: self.version.unwrap(),
        })
    }
}

/// HTTP connector that blocks outgoing requests to private IPs with support
/// for HTTPS and optionally proxying via SOCKS5 or HTTP(S).
#[derive(Clone)]
enum SvixHttpsConnector {
    Regular(HttpsConnector<NonLocalHttpConnector>),
    Socks5Proxy {
        proxy: HttpsConnector<SocksV5<NonLocalHttpConnector>>,
        bypass: HttpsConnector<NonLocalHttpConnector>,
        matcher: Arc<Matcher>,
    },
    HttpProxy {
        proxy: HttpsConnector<Tunnel<NonLocalHttpConnector>>,
        bypass: HttpsConnector<NonLocalHttpConnector>,
        matcher: Arc<Matcher>,
    },
}

impl SvixHttpsConnector {
    fn new(
        inner: NonLocalHttpConnector,
        proxy_cfg: Option<&ProxyConfig>,
        disable_tls_verification: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let https =
            HttpsConnector::with_connector(inner.clone(), ssl_builder(disable_tls_verification))?;

        let matcher = |proxy_url: String, noproxy: Option<ProxyBypassCfg>| -> Arc<Matcher> {
            let mut matcher = Matcher::builder().all(proxy_url);
            if let Some(noproxy) = noproxy {
                matcher = matcher.no(noproxy.0);
            }
            Arc::new(matcher.build())
        };

        match proxy_cfg {
            Some(proxy_cfg) => match proxy_cfg.addr.clone() {
                ProxyAddr::Socks5(proxy_addr) => {
                    let matcher = matcher(proxy_addr.to_string(), proxy_cfg.noproxy.clone());
                    let socks = SocksV5::new(proxy_addr, inner).local_dns(true);
                    let socks_https = HttpsConnector::with_connector(
                        socks,
                        ssl_builder(disable_tls_verification),
                    )?;
                    Ok(Self::Socks5Proxy {
                        proxy: socks_https,
                        bypass: https,
                        matcher,
                    })
                }
                ProxyAddr::Http(proxy_addr) => {
                    let matcher = matcher(proxy_addr.to_string(), proxy_cfg.noproxy.clone());
                    let tunnel = Tunnel::new(proxy_addr, inner);
                    let tunnel_https = HttpsConnector::with_connector(
                        tunnel,
                        ssl_builder(disable_tls_verification),
                    )?;
                    Ok(Self::HttpProxy {
                        proxy: tunnel_https,
                        bypass: https,
                        matcher,
                    })
                }
            },
            None => Ok(Self::Regular(https)),
        }
    }
}

impl Service<Uri> for SvixHttpsConnector {
    type Response = MaybeHttpsStream<TokioIo<TcpStream>>;
    type Error = Box<dyn std::error::Error + Send + Sync>;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(
        &mut self,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        match self {
            Self::Regular(inner) => inner.poll_ready(cx),
            Self::Socks5Proxy { proxy, bypass, .. } => {
                ready!(proxy.poll_ready(cx)?);
                ready!(bypass.poll_ready(cx)?);
                Poll::Ready(Ok(()))
            }
            Self::HttpProxy { proxy, bypass, .. } => {
                ready!(proxy.poll_ready(cx)?);
                ready!(bypass.poll_ready(cx)?);
                Poll::Ready(Ok(()))
            }
        }
    }

    fn call(&mut self, req: Uri) -> Self::Future {
        match self {
            Self::Regular(inner) => Box::pin(inner.call(req)),
            Self::Socks5Proxy {
                proxy,
                bypass,
                matcher,
                ..
            } => match matcher.intercept(&req) {
                Some(_) => Box::pin(proxy.call(req)),
                None => Box::pin(bypass.call(req)),
            },
            Self::HttpProxy {
                proxy,
                bypass,
                matcher,
                ..
            } => match matcher.intercept(&req) {
                Some(_) => Box::pin(proxy.call(req)),
                None => Box::pin(bypass.call(req)),
            },
        }
    }
}

/// A plain-HTTP connector that blocks outgoing requests to private IPs.
type NonLocalHttpConnector = HttpConnector<NonLocalDnsResolver>;

/// A DNS resolver that produces an error for names that resolve to private IPs.
///
/// Specific private subnets or domain names may be whitelisted.
#[derive(Clone, Debug)]
struct NonLocalDnsResolver {
    resolver: Arc<OnceCell<TokioResolver>>,
    whitelist_nets: Arc<Vec<IpNet>>,
    whitelist_names: Arc<Vec<String>>,
}

impl NonLocalDnsResolver {
    pub fn new(whitelist_nets: Arc<Vec<IpNet>>, whitelist_names: Arc<Vec<String>>) -> Self {
        NonLocalDnsResolver {
            resolver: Arc::new(OnceCell::new()),
            whitelist_nets,
            whitelist_names,
        }
    }
}

impl Service<Name> for NonLocalDnsResolver {
    type Response = SocketAddrs;
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, _cx: &mut std::task::Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, name: Name) -> Self::Future {
        let this = self.clone();
        let whitelist_nets = self.whitelist_nets.clone();
        let whitelist_names = self.whitelist_names.clone();

        Box::pin(async move {
            let resolver = this.resolver.get_or_try_init(new_resolver).await?;

            let whitelisted_name = whitelist_names
                .iter()
                .any(|whitelisted| whitelisted == name.as_str());

            let mut addresses = resolver
                .lookup_ip(name.as_str())
                .await?
                .iter()
                .collect::<VecDeque<_>>();

            if !addresses.is_empty() {
                addresses.retain(move |ip| {
                    is_allowed(*ip)
                        || whitelist_nets.iter().any(|subnet| subnet.contains(ip))
                        || whitelisted_name
                });
                if addresses.is_empty() {
                    return Err(Error::BlockedIp);
                }
            }

            Ok(SocketAddrs {
                filtered_addresses: addresses,
            })
        })
    }
}

pub struct SocketAddrs {
    filtered_addresses: VecDeque<IpAddr>,
}

impl Iterator for SocketAddrs {
    type Item = SocketAddr;

    fn next(&mut self) -> Option<Self::Item> {
        self.filtered_addresses
            .pop_front()
            .map(|item| SocketAddr::from((item, 0)))
    }
}

async fn new_resolver() -> Result<TokioResolver, NetError> {
    tokio::task::spawn_blocking(|| {
        let mut builder = Resolver::builder_tokio()?;
        builder.options_mut().ip_strategy =
            hickory_resolver::config::LookupIpStrategy::Ipv4thenIpv6;
        builder.build()
    })
    .await
    .unwrap_or_else(|e| std::panic::resume_unwind(e.into_panic()))
}

pub fn is_allowed(addr: IpAddr) -> bool {
    match addr.to_canonical() {
        IpAddr::V4(addr) => {
            !(addr.is_private()
                || addr.is_loopback()
                || addr.is_link_local()
                || addr.is_broadcast()
                || addr.is_multicast()
                || addr.is_documentation()
                || is_shared(addr)
                || is_reserved(addr)
                || is_benchmarking(addr)
                || starts_with_zero(addr))
        }
        IpAddr::V6(addr) => {
            !(addr.is_multicast()
                || addr.is_loopback()
                || addr.is_unspecified()
                || is_unicast_link_local(addr)
                || is_unique_local(addr)
                || is_documentation_v6(addr)
                || is_discard_v6(addr)
                || is_6to4_or_nat64_v6(addr)
                || is_srv6(addr)
                || is_ietf_reserved_v6(addr))
        }
    }
}

#[inline(always)]
fn is_shared(addr: Ipv4Addr) -> bool {
    static CGNAT: Ipv4Net = Ipv4Net::new_assert(Ipv4Addr::new(100, 64, 0, 0), 10);

    CGNAT.contains(&addr)
}

#[inline(always)]
fn is_reserved(addr: Ipv4Addr) -> bool {
    static IETF_RESERVED_1: Ipv4Net = Ipv4Net::new_assert(Ipv4Addr::new(192, 0, 0, 0), 24);
    static IETF_RESERVED_2: Ipv4Net = Ipv4Net::new_assert(Ipv4Addr::new(192, 88, 99, 0), 24);
    static CLASS_E: Ipv4Net = Ipv4Net::new_assert(Ipv4Addr::new(240, 0, 0, 0), 4);

    // note: revisit allowing class E addresses in the future when ipocalypse gets more dire

    IETF_RESERVED_1.contains(&addr) || IETF_RESERVED_2.contains(&addr) || CLASS_E.contains(&addr)
}

#[inline(always)]
fn is_benchmarking(addr: Ipv4Addr) -> bool {
    static BENCHMARKING: Ipv4Net = Ipv4Net::new_assert(Ipv4Addr::new(198, 18, 0, 0), 15);

    BENCHMARKING.contains(&addr)
}

#[inline(always)]
fn starts_with_zero(addr: Ipv4Addr) -> bool {
    addr.octets()[0] == 0
}

#[inline(always)]
fn is_unicast_link_local(addr: Ipv6Addr) -> bool {
    // technically only fe80::/64 are link-local, but fe80::/10 are all reserved for it
    static V6_LL: Ipv6Net = Ipv6Net::new_assert(Ipv6Addr::new(0xfe80, 0, 0, 0, 0, 0, 0, 0), 10);

    V6_LL.contains(&addr)
}

#[inline(always)]
fn is_unique_local(addr: Ipv6Addr) -> bool {
    static ULA: Ipv6Net = Ipv6Net::new_assert(Ipv6Addr::new(0xfc00, 0, 0, 0, 0, 0, 0, 0), 7);

    ULA.contains(&addr)
}

#[inline(always)]
fn is_documentation_v6(addr: Ipv6Addr) -> bool {
    static V6_DOCUMENTATION_1: Ipv6Net =
        Ipv6Net::new_assert(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0), 32);
    static V6_DOCUMENTATION_2: Ipv6Net =
        Ipv6Net::new_assert(Ipv6Addr::new(0x3fff, 0, 0, 0, 0, 0, 0, 0), 20);

    V6_DOCUMENTATION_1.contains(&addr) || V6_DOCUMENTATION_2.contains(&addr)
}

#[inline(always)]
fn is_discard_v6(addr: Ipv6Addr) -> bool {
    static V6_DISCARD: Ipv6Net = Ipv6Net::new_assert(Ipv6Addr::new(0x100, 0, 0, 0, 0, 0, 0, 0), 64);

    V6_DISCARD.contains(&addr)
}

#[inline(always)]
fn is_6to4_or_nat64_v6(addr: Ipv6Addr) -> bool {
    static IP6TO4: Ipv6Net = Ipv6Net::new_assert(Ipv6Addr::new(0x2002, 0, 0, 0, 0, 0, 0, 0), 16);
    static NAT64: Ipv6Net = Ipv6Net::new_assert(Ipv6Addr::new(0x64, 0xff9b, 0, 0, 0, 0, 0, 0), 96);
    static LOCAL_NAT64: Ipv6Net =
        Ipv6Net::new_assert(Ipv6Addr::new(0x64, 0xff9b, 0x1, 0, 0, 0, 0, 0), 48);

    IP6TO4.contains(&addr) || NAT64.contains(&addr) || LOCAL_NAT64.contains(&addr)
}

#[inline(always)]
fn is_srv6(addr: Ipv6Addr) -> bool {
    static SRV6: Ipv6Net = Ipv6Net::new_assert(Ipv6Addr::new(0x5f00, 0, 0, 0, 0, 0, 0, 0), 16);

    SRV6.contains(&addr)
}

// Covers IPv4-compatible (::/96) and SIIT (::ffff:0:0:0/96) addresses, which
// `to_canonical` does not unmap.
#[inline(always)]
fn is_ietf_reserved_v6(addr: Ipv6Addr) -> bool {
    static V6_RESERVED: Ipv6Net = Ipv6Net::new_assert(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0), 8);

    V6_RESERVED.contains(&addr)
}

#[cfg(test)]
mod tests {
    use std::{
        net::{IpAddr, TcpListener},
        path::PathBuf,
        sync::Arc,
    };

    use axum::{Router, routing};
    use axum_server::tls_openssl::{OpenSSLAcceptor, OpenSSLConfig};
    use bytes::Bytes;
    use http::{HeaderValue, Method, Version, header::AUTHORIZATION};
    use ipnet::IpNet;

    use super::{RequestBuilder, WebhookClient, is_allowed, read_body_up_to};
    use crate::core::types::CasePreservingHeaderMap;

    #[test]
    fn is_allowed_test() {
        // RFC 1918
        assert!(!is_allowed(IpAddr::from([10, 254, 0, 0])));
        assert!(!is_allowed(IpAddr::from([192, 168, 10, 65])));
        assert!(!is_allowed(IpAddr::from([172, 16, 10, 65])));
        // 0-prefix (mostly unused except for unspec)
        assert!(!is_allowed(IpAddr::from([0, 1, 2, 3])));
        // unspec
        assert!(!is_allowed(IpAddr::from([0, 0, 0, 0])));
        // the many faces of loopback
        assert!(!is_allowed(IpAddr::from([127, 0, 0, 1])));
        assert!(!is_allowed(IpAddr::from([127, 0, 0, 254])));
        assert!(!is_allowed(IpAddr::from([127, 254, 254, 254])));
        // link-local
        assert!(!is_allowed(IpAddr::from([169, 254, 45, 1])));
        // broadcast
        assert!(!is_allowed(IpAddr::from([255, 255, 255, 255])));
        // multicast
        assert!(!is_allowed(IpAddr::from([224, 1, 2, 3])));
        assert!(!is_allowed(IpAddr::from([233, 252, 0, 16])));
        // protocol-reserved
        assert!(!is_allowed(IpAddr::from([192, 0, 0, 0])));
        assert!(!is_allowed(IpAddr::from([192, 0, 0, 255])));
        // TEST-NET-1
        assert!(!is_allowed(IpAddr::from([192, 0, 2, 255])));
        // TEST-NET-2
        assert!(!is_allowed(IpAddr::from([198, 51, 100, 65])));
        // TEST-NET-3
        assert!(!is_allowed(IpAddr::from([203, 0, 113, 6])));
        // CGNAT
        assert!(!is_allowed(IpAddr::from([100, 100, 0, 0])));
        // ipv6-ipv4 relay
        assert!(!is_allowed(IpAddr::from([192, 88, 99, 3])));
        // benchmarking
        assert!(!is_allowed(IpAddr::from([198, 18, 0, 0])));
        // class E
        assert!(!is_allowed(IpAddr::from([240, 240, 240, 240])));

        assert!(is_allowed(IpAddr::from([1, 1, 1, 1])));
        assert!(is_allowed(IpAddr::from([8, 8, 8, 8])));

        assert!(!is_allowed("::0".parse::<IpAddr>().unwrap()));
        assert!(!is_allowed("::1".parse::<IpAddr>().unwrap()));
        assert!(is_allowed(
            "2001:4860:4860::8888".parse::<IpAddr>().unwrap()
        ));
        assert!(is_allowed("::ffff:8.8.8.8".parse::<IpAddr>().unwrap()));
        assert!(!is_allowed("::ffff:127.0.0.1".parse::<IpAddr>().unwrap()));
        assert!(!is_allowed("::ffff:0.0.0.1".parse::<IpAddr>().unwrap()));
        // documentatiion
        assert!(!is_allowed("2001:db8::1".parse::<IpAddr>().unwrap()));
        // documentation
        assert!(!is_allowed("3fff::dead:beef".parse::<IpAddr>().unwrap()));
        // link-local
        assert!(!is_allowed("fe80::dead:beef".parse::<IpAddr>().unwrap()));
        // from fe80::/10, but not in the link-local space of fe80::/64
        assert!(!is_allowed(
            "febf:ffff::dead:beef".parse::<IpAddr>().unwrap()
        ));
        // ula
        assert!(!is_allowed(
            "fdee:3A45:9057::0001".parse::<IpAddr>().unwrap()
        ));
        // tailscale's ULA allocation
        assert!(!is_allowed("fd7a:115c:a1e0::1".parse::<IpAddr>().unwrap()));
        // 6to4 encoding of a legitimate IPv4 public address
        assert!(!is_allowed(
            "2002:c000:0204::dead:beef".parse::<IpAddr>().unwrap()
        ));
        // 6to4 encoding of a IPv4 private address
        assert!(!is_allowed(
            "2002:c0a8:0001::dead:beef".parse::<IpAddr>().unwrap()
        ));
        // NAT64 encoding of a private address
        assert!(!is_allowed("64:ff9b::c0a8:0".parse::<IpAddr>().unwrap()));
        // NAT64 encoding of a public address
        assert!(!is_allowed("64:ff9b::808:808".parse::<IpAddr>().unwrap()));
        // NAT64 encoding of a private address
        assert!(!is_allowed("64:ff9b::c0a8:0000".parse::<IpAddr>().unwrap()));
        // SRv6
        assert!(!is_allowed("5f00::dead:beef".parse::<IpAddr>().unwrap()));
        // local NAT
        assert!(!is_allowed(
            "64:ff9b:1::dead:beef".parse::<IpAddr>().unwrap()
        ));
        // discard address
        assert!(!is_allowed("100::1:2:3:4".parse::<IpAddr>().unwrap()));
        // IPv4-compatible
        assert!(!is_allowed("::7f00:1".parse::<IpAddr>().unwrap()));
        assert!(!is_allowed("::808:808".parse::<IpAddr>().unwrap()));
        // SIIT IPv4-translated
        assert!(!is_allowed("::ffff:0:7f00:1".parse::<IpAddr>().unwrap()));
        assert!(!is_allowed("::ffff:0:808:808".parse::<IpAddr>().unwrap()));
    }

    #[test]
    fn test_builder() {
        match RequestBuilder::default().build() {
            Err(e) => assert_eq!("Build failed: uri missing; version missing", e.to_string()),
            Ok(_) => panic!(),
        }

        assert!(
            RequestBuilder::default()
                .version(Version::HTTP_11)
                .build()
                .is_err()
        );

        assert!(
            RequestBuilder::default()
                .uri_str("http://127.0.0.1/")
                .unwrap()
                .version(Version::HTTP_11)
                .build()
                .is_ok()
        );
    }

    #[test]
    fn test_header_casings() {
        let mut hdrs = CasePreservingHeaderMap::new();
        hdrs.try_insert("tEsT-header-1", HeaderValue::from_static("value"))
            .unwrap();

        let req = RequestBuilder::default()
            .uri_str("http://127.0.0.1/")
            .unwrap()
            .version(Version::HTTP_11)
            .headers(hdrs)
            .build()
            .unwrap();

        assert_eq!(
            req.header_names
                .unwrap()
                .get("test-header-1".parse().unwrap())
                .unwrap(),
            "tEsT-header-1".as_bytes()
        );
        assert_eq!(
            req.headers.get("test-header-1").unwrap(),
            HeaderValue::from_static("value")
        );
    }

    #[test]
    fn test_url_basic_auth() {
        let req = RequestBuilder::default()
            .uri_str("http://test:123@127.0.0.1/")
            .unwrap()
            .version(Version::HTTP_11)
            .build()
            .unwrap();

        assert_eq!(req.headers[&AUTHORIZATION], "Basic dGVzdDoxMjM=".as_bytes());

        let req_user_only = RequestBuilder::default()
            .uri_str("http://test:@127.0.0.1/")
            .unwrap()
            .version(Version::HTTP_11)
            .build()
            .unwrap();

        assert_eq!(
            req_user_only.headers.get("authorization").unwrap(),
            "Basic dGVzdDo=".as_bytes()
        );

        let req_pass_only = RequestBuilder::default()
            .uri_str("http://:123@127.0.0.1/")
            .unwrap()
            .version(Version::HTTP_11)
            .build()
            .unwrap();

        assert_eq!(
            req_pass_only.headers.get("authorization").unwrap(),
            "Basic OjEyMw==".as_bytes()
        );

        let req_no_basic_auth = RequestBuilder::default()
            .uri_str("http://127.0.0.1/")
            .unwrap()
            .version(Version::HTTP_11)
            .build()
            .unwrap();

        assert!(req_no_basic_auth.headers.get("authorization").is_none());

        let req_special_chars = RequestBuilder::default()
            .uri_str("http://test==:123==@127.0.0.1/")
            .unwrap()
            .version(Version::HTTP_11)
            .build()
            .unwrap();

        assert_eq!(
            req_special_chars.headers.get("authorization").unwrap(),
            "Basic dGVzdD09OjEyMz09".as_bytes()
        );
    }

    #[test]
    fn test_host_header() {
        let req = RequestBuilder::default()
            .uri_str("http://127.0.0.1/")
            .unwrap()
            .version(Version::HTTP_11)
            .build()
            .unwrap();

        assert_eq!(req.headers.get("host").unwrap(), "127.0.0.1".as_bytes());

        let req_with_port = RequestBuilder::default()
            .uri_str("http://127.0.0.1:8000/")
            .unwrap()
            .version(Version::HTTP_11)
            .build()
            .unwrap();

        assert_eq!(
            req_with_port.headers.get("host").unwrap(),
            "127.0.0.1:8000".as_bytes()
        );
    }

    #[tokio::test]
    async fn test_tls_verification_disable() {
        // Self-signed certificates are expected to be found in `server/svix-server/tests/static` from
        // the repository root.
        //
        // Some have been pre-generated into that directory via the following command:
        //
        // ```
        // openssl req -x509 -newkey rsa:4096 -keyout ex_key.pem -out ex_cert.pem -sha256 \
        // -days 36500 -nodes
        // ```
        //
        // Then, via the interactive prompt, a `.` was entered for all fields but the common name,
        // which was set to `localhost`.
        //
        // NOTE: It doesn't really matter the contents of these files as long as they are a valid key
        // and certificate that is self-signed, expired, or otherwise unable to pass verification.
        let dir: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "static"]
            .iter()
            .collect();
        let config =
            OpenSSLConfig::from_pem_file(dir.join("ex_cert.pem"), dir.join("ex_key.pem")).unwrap();
        let acceptor = OpenSSLAcceptor::new(config);

        let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("https://{}/", tcp.local_addr().unwrap());

        let app = Router::new().route("/", routing::any(|| async { "Hello" }));

        let _jh = tokio::spawn(async {
            axum_server::from_tcp(tcp)
                .acceptor(acceptor)
                .serve(app.into_make_service())
                .await
                .unwrap();
        });

        let request = RequestBuilder::default()
            .method(Method::GET)
            .uri_str(&url)
            .unwrap()
            .version(Version::HTTP_11)
            .build()
            .unwrap();

        let whitelist = Arc::new(vec![IpNet::new("127.0.0.1".parse().unwrap(), 0).unwrap()]);

        // Assert that a [`WebhookClient`] without the disabled flag will err on making to a request
        // to this server with the self-signed certificate
        let whc_with_validation = WebhookClient::new(Some(whitelist.clone()), None, false, None);
        assert!(
            whc_with_validation
                .execute(request.clone(), 100)
                .await
                .is_err()
        );

        // And assert that when the flag is enabled, that it will succeed
        let whc_without_validation = WebhookClient::new(Some(whitelist), None, true, None);
        assert!(whc_without_validation.execute(request, 100).await.is_ok());
    }

    macro_rules! assert_should_be_blocked {
        ($url:tt, $expected:literal) => {
            let request = RequestBuilder::default()
                .method(Method::GET)
                .uri_str($url)
                .expect("URL should parse")
                .version(Version::HTTP_2)
                .build()
                .expect("builder should... build...");
            assert_eq!(request.blocked_ip(&[]), $expected);
        };
    }

    #[test]
    fn test_blocked_ip() {
        assert_should_be_blocked!("https://127.0.0.1", true);
        assert_should_be_blocked!("https://8.8.8.8", false);
        assert_should_be_blocked!("https://[::1]", true);
        assert_should_be_blocked!("https://[::1]:9876", true);
        assert_should_be_blocked!("https://@[::1]:9876", true);
        assert_should_be_blocked!("https://1:2@[::1]:9876", true);
        assert_should_be_blocked!(
            "https://[0000:0000:0000:0000:0000:ffff:7f00:0001]:9854",
            true
        );
        // there are a couple of edge-cases that we don't test here because the `url`
        // crate can't parse them; the next test is making sure they they still aren't parsed
        // if the `url` crate ever adds support for bracked IPv4 literals or IPv6 literals
        // with scopes, make sure to add tests here
    }

    #[test]
    fn test_url_does_not_parse_some_edge_cases() {
        assert_matches::assert_matches!(url::Url::try_from("https://[127.0.0.1]"), Err(_));
        assert_matches::assert_matches!(url::Url::try_from("https://[::1%lo]"), Err(_));
        // this one is technically illegal, but some (permissive) libraries allow
        // it
        assert_matches::assert_matches!(url::Url::try_from("https://::1"), Err(_));
    }

    #[tokio::test]
    async fn test_read_body_up_to_stops_at_limit() {
        use std::{
            convert::Infallible,
            sync::{
                Arc,
                atomic::{AtomicUsize, Ordering},
            },
        };

        use http_body_util::StreamBody;
        use hyper::body::Frame;

        let frames_read = Arc::new(AtomicUsize::new(0));
        let counter = frames_read.clone();
        let frames = futures::stream::iter((0..100).map(move |_| {
            counter.fetch_add(1, Ordering::Relaxed);
            Ok::<_, Infallible>(Frame::data(Bytes::from(vec![b'a'; 1000])))
        }));

        let bytes = read_body_up_to(StreamBody::new(frames), 2500)
            .await
            .unwrap();

        assert_eq!(bytes.len(), 2500);
        assert_eq!(frames_read.load(Ordering::Relaxed), 3);
    }

    #[tokio::test]
    async fn test_read_body_up_to_keeps_short_body() {
        let body = http_body_util::Full::new(Bytes::from_static(b"short"));

        let bytes = read_body_up_to(body, 2500).await.unwrap();

        assert_eq!(bytes, Bytes::from_static(b"short"));
    }
}
