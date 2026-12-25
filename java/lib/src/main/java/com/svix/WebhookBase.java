package com.svix;

import com.svix.exceptions.EmptyWebhookSecretException;
import com.svix.exceptions.WebhookSigningException;
import com.svix.exceptions.WebhookVerificationException;

import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Base class containing all shared webhook verification logic.
 * Used by both the Java 8 and Java 11 implementations.
 * Package-private to prevent extension outside this package.
 *
 * <p>Signing and verification are delegated to the
 * <a href="https://github.com/standard-webhooks/standard-webhooks">Standard Webhooks</a> library.
 */
abstract class WebhookBase {
    public static final String SECRET_PREFIX = "whsec_";
    public static final String SVIX_MSG_ID_KEY = "svix-id";
    public static final String SVIX_MSG_SIGNATURE_KEY = "svix-signature";
    public static final String SVIX_MSG_TIMESTAMP_KEY = "svix-timestamp";
    public static final String UNBRANDED_MSG_ID_KEY = "webhook-id";
    public static final String UNBRANDED_MSG_SIGNATURE_KEY = "webhook-signature";
    public static final String UNBRANDED_MSG_TIMESTAMP_KEY = "webhook-timestamp";

    private final com.standardwebhooks.Webhook inner;

    protected WebhookBase(final String secret)
            throws EmptyWebhookSecretException {
        try {
            this.inner = new com.standardwebhooks.Webhook(secret);
        } catch (com.standardwebhooks.exceptions.EmptyWebhookSecretException e) {
            throw new EmptyWebhookSecretException(e.getMessage());
        }
    }

    protected WebhookBase(final byte[] secret)
            throws EmptyWebhookSecretException {
        try {
            this.inner = new com.standardwebhooks.Webhook(secret);
        } catch (com.standardwebhooks.exceptions.EmptyWebhookSecretException e) {
            throw new EmptyWebhookSecretException(e.getMessage());
        }
    }

    public void verify(final String payload, final Map<String, List<String>> headers)
            throws WebhookVerificationException {
        String msgId = firstHeader(headers, SVIX_MSG_ID_KEY);
        String msgSignature = firstHeader(headers, SVIX_MSG_SIGNATURE_KEY);
        String msgTimestamp = firstHeader(headers, SVIX_MSG_TIMESTAMP_KEY);

        if (msgId == null || msgSignature == null || msgTimestamp == null) {
            // fallback to unbranded
            msgId = firstHeader(headers, UNBRANDED_MSG_ID_KEY);
            msgSignature = firstHeader(headers, UNBRANDED_MSG_SIGNATURE_KEY);
            msgTimestamp = firstHeader(headers, UNBRANDED_MSG_TIMESTAMP_KEY);
        }

        Map<String, List<String>> standardHeaders = new HashMap<>();
        putHeader(standardHeaders, UNBRANDED_MSG_ID_KEY, msgId);
        putHeader(standardHeaders, UNBRANDED_MSG_SIGNATURE_KEY, msgSignature);
        putHeader(standardHeaders, UNBRANDED_MSG_TIMESTAMP_KEY, msgTimestamp);

        try {
            this.inner.verify(payload, standardHeaders);
        } catch (com.standardwebhooks.exceptions.WebhookVerificationException e) {
            throw new WebhookVerificationException(e.getMessage());
        }
    }

    public String sign(final String msgId, final long timestamp, final String payload)
            throws WebhookSigningException {
        try {
            return this.inner.sign(msgId, timestamp, payload);
        } catch (com.standardwebhooks.exceptions.WebhookSigningException e) {
            throw new WebhookSigningException(e.getMessage());
        }
    }

    private static void putHeader(
            final Map<String, List<String>> headers, final String name, final String value) {
        if (value != null) {
            headers.put(name, Collections.singletonList(value));
        }
    }

    private static String firstHeader(
            final Map<String, List<String>> headers, final String name) {
        for (Map.Entry<String, List<String>> entry : headers.entrySet()) {
            if (entry.getKey().equalsIgnoreCase(name)) {
                List<String> values = entry.getValue();
                if (values != null && !values.isEmpty()) {
                    return values.get(0);
                }
            }
        }
        return null;
    }
}
