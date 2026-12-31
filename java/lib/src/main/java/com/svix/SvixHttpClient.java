package com.svix;

import java.io.IOException;
import java.io.InterruptedIOException;
import java.time.Duration;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ThreadLocalRandom;

import com.fasterxml.jackson.databind.ObjectMapper;
import com.svix.exceptions.ApiException;

import okhttp3.Headers;
import okhttp3.HttpUrl;
import okhttp3.MediaType;
import okhttp3.OkHttpClient;
import okhttp3.Request;
import okhttp3.RequestBody;
import okhttp3.Response;

public class SvixHttpClient {
    private final HttpUrl baseUrl;
    private final Map<String, String> defaultHeaders;
    private final List<Long> retrySchedule;
    private final OkHttpClient client;
    private final ObjectMapper objectMapper;

    public SvixHttpClient(
            HttpUrl rawBaseUrl, Map<String, String> defaultHeaders, List<Long> retrySchedule) {
        String path = rawBaseUrl.encodedPath();
        if (path.length() > 1 && path.endsWith("/")) {
            String trimmedPath = path.replaceAll("/+$", "");
            this.baseUrl =
                    rawBaseUrl.newBuilder()
                            .encodedPath(trimmedPath.isEmpty() ? "/" : trimmedPath)
                            .build();
        } else {
            this.baseUrl = rawBaseUrl;
        }
        this.defaultHeaders = defaultHeaders;
        this.retrySchedule = retrySchedule;
        this.client = new OkHttpClient.Builder().callTimeout(Duration.ofSeconds(15)).retryOnConnectionFailure(false).build();

        this.objectMapper = Utils.getObjectMapper();
    }

    public HttpUrl.Builder newUrlBuilder() {
        return new HttpUrl.Builder()
                .scheme(baseUrl.scheme())
                .host(baseUrl.host())
                .port(baseUrl.port());
    }

    public HttpUrl getBaseUrl() {
        return baseUrl;
    }

    /** Puts the path of the configured server URL, if it has one, before the API path. */
    private HttpUrl withBasePath(HttpUrl url) {
        String basePath = baseUrl.encodedPath();
        if (basePath.equals("/")) {
            return url;
        }
        return url.newBuilder().encodedPath(basePath + url.encodedPath()).build();
    }

    private static boolean shouldRetry(int statusCode) {
        return statusCode >= 500 || statusCode == 423 || statusCode == 408;
    }

    public <Req, Res> Res executeRequest(
            String method, HttpUrl url, Headers headers, Req reqBody, Class<Res> responseClass)
            throws ApiException, IOException {
        Request.Builder reqBuilder = new Request.Builder().url(withBasePath(url));

        // Handle request body
        String jsonBody = "";
        if (reqBody != null) {
            jsonBody = objectMapper.writeValueAsString(reqBody);
            RequestBody body = RequestBody.create(jsonBody, MediaType.parse("application/json"));
            reqBuilder.method(method, body);
        } else if (method.equals("POST") || method.equals("PUT") || method.equals("PATCH")) {
            reqBuilder.method(method, RequestBody.create(new byte[0]));
        } else {
            reqBuilder.method(method, null);
        }

        // Add default headers
        defaultHeaders.forEach(reqBuilder::addHeader);

        String idempotencyKey = headers == null ? null : headers.get("idempotency-key");
        if ((idempotencyKey == null || idempotencyKey.isEmpty()) && method.toUpperCase() == "POST") {
                reqBuilder.addHeader("idempotency-key", "auto_" + UUID.randomUUID().toString());
        }

        // Add custom headers if present
        if (headers != null) {
            headers.forEach(pair -> reqBuilder.addHeader(pair.getFirst(), pair.getSecond()));
        }

        reqBuilder.addHeader(
                "svix-req-id",
                String.valueOf(ThreadLocalRandom.current().nextLong(0, Long.MAX_VALUE)));

        Request request = reqBuilder.build();
        Response response = executeRequestWithRetry(request, jsonBody);

        if (response.body() == null) {
            throw new ApiException("Body is null", response.code(), "");
        }

        String bodyString = response.body().string();

        if (response.code() == 204) {
            return null;
        }

        if (response.code() >= 200 && response.code() < 300) {
            return objectMapper.readValue(bodyString, responseClass);
        }

        throw new ApiException(
                "Non 200 status code: `" + response.code() + "`", response.code(), bodyString);
    }

    private Response executeRequestWithRetry(Request request, String body) throws IOException {
        Request currentRequest = request;
        for (int retryCount = 0; retryCount < retrySchedule.size(); retryCount++) {
            try {
                Response response = client.newCall(currentRequest).execute();
                if (!shouldRetry(response.code())) {
                    return response;
                }
                response.close();
            } catch (IOException e) {
                // Network errors (timeouts, connection failures, etc.) are retried
            }

            try {
                Thread.sleep(retrySchedule.get(retryCount));
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new InterruptedIOException("Request was interrupted");
            }

            currentRequest =
                    request.newBuilder()
                            .header("svix-retry-count", String.valueOf(retryCount + 1))
                            .build();
        }
        return client.newCall(currentRequest).execute();
    }
}
