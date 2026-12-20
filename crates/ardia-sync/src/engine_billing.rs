use ardia_state::sync_api::{BillingState, BillingView, relay_url};

use crate::SyncEngine;

fn is_allowed_billing_url(url: &str, expected_prefix: &str, relay_base: &str) -> bool {
    if url.starts_with(expected_prefix) {
        return true;
    }
    let loopback_relay =
        relay_base.starts_with("http://127.0.0.1") || relay_base.starts_with("http://localhost");
    loopback_relay && (url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost"))
}

impl SyncEngine {
    fn active_relay_client(&self) -> Result<(String, std::sync::Arc<crate::relay::Relay>), String> {
        let (folder, device) = {
            let doc = self.doc.lock();
            if !doc.enabled {
                return Err("Turn on Ardia Sync first.".to_owned());
            }
            (doc.folder.clone(), doc.device_id.clone())
        };
        let url = folder
            .as_deref()
            .and_then(relay_url)
            .ok_or_else(|| "Billing is only used with Ardia Sync.".to_owned())?
            .to_owned();
        let device_id = device.ok_or_else(|| "No active sync device.".to_owned())?;
        let keys = self
            .keys
            .keys()
            .ok_or_else(|| "Ardia Sync is locked.".to_owned())?;
        let client = self
            .relay_for(&url, &keys, &device_id)
            .map_err(|_| "Ardia Sync relay is unavailable.".to_owned())?;
        Ok((url, client))
    }

    pub fn billing_status(&self) -> Result<BillingView, String> {
        let (_, client) = self.active_relay_client()?;
        let status = client.fetch_entitlement().map_err(|e| e.to_string())?;
        let state = if status.status == "free" {
            BillingState::Free
        } else if status.active && status.in_grace {
            BillingState::Grace
        } else if status.active {
            BillingState::Active
        } else if status.status == "none" {
            BillingState::Required
        } else {
            BillingState::Expired
        };
        Ok(BillingView {
            state,
            current_period_end_ms: status.current_period_end_ms,
            grace_until_ms: status.grace_until_ms,
            cancel_at_period_end: status.cancel_at_period_end,
        })
    }

    pub fn open_billing_checkout(&self, open_url: impl Fn(&str)) -> Result<(), String> {
        let (relay_base, client) = self.active_relay_client()?;
        let reply = client
            .create_billing_checkout()
            .map_err(|e| e.to_string())?;
        if !is_allowed_billing_url(&reply.url, "https://checkout.stripe.com/", &relay_base) {
            return Err("Sync relay returned an unexpected checkout address.".to_owned());
        }
        open_url(&reply.url);
        Ok(())
    }

    pub fn open_billing_portal(&self, open_url: impl Fn(&str)) -> Result<(), String> {
        let (relay_base, client) = self.active_relay_client()?;
        let reply = client.create_billing_portal().map_err(|e| e.to_string())?;
        if !is_allowed_billing_url(&reply.url, "https://billing.stripe.com/", &relay_base) {
            return Err("Sync relay returned an unexpected billing portal address.".to_owned());
        }
        open_url(&reply.url);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::is_allowed_billing_url;

    #[test]
    fn billing_redirect_guard_blocks_spoofed_hosts() {
        let prod = "https://sync.ardia.dev";
        assert!(is_allowed_billing_url(
            "https://checkout.stripe.com/c/pay/cs_123",
            "https://checkout.stripe.com/",
            prod
        ));
        assert!(is_allowed_billing_url(
            "https://billing.stripe.com/p/session/bps_123",
            "https://billing.stripe.com/",
            prod
        ));
        assert!(!is_allowed_billing_url(
            "https://checkout.stripe.com.evil.example/c/pay/cs_123",
            "https://checkout.stripe.com/",
            prod
        ));
        assert!(!is_allowed_billing_url(
            "https://checkout.stripe.com@evil.example/c/pay/cs_123",
            "https://checkout.stripe.com/",
            prod
        ));
        assert!(!is_allowed_billing_url(
            "http://127.0.0.1:4321/checkout/cs_123",
            "https://checkout.stripe.com/",
            prod
        ));
        assert!(is_allowed_billing_url(
            "http://127.0.0.1:4321/checkout/cs_123",
            "https://checkout.stripe.com/",
            "http://127.0.0.1:9999"
        ));
    }
}
