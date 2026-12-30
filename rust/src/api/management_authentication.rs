// this file is @generated
use super::ManagementAuthenticationApiKey;
use crate::Configuration;

pub struct ManagementAuthentication<'a> {
    cfg: &'a Configuration,
}

impl<'a> ManagementAuthentication<'a> {
    pub(super) fn new(cfg: &'a Configuration) -> Self {
        Self { cfg }
    }

    pub fn api_key(&self) -> ManagementAuthenticationApiKey<'a> {
        ManagementAuthenticationApiKey::new(self.cfg)
    }
}
