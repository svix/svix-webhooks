package com.svix.kotlin

import com.svix.kotlin.exceptions.EmptyWebhookSecretException
import com.svix.kotlin.exceptions.WebhookSigningException
import com.svix.kotlin.exceptions.WebhookVerificationException
import java.net.http.HttpHeaders

/**
 * Verifies and signs webhooks, delegating to the
 * [Standard Webhooks](https://github.com/standard-webhooks/standard-webhooks) library.
 */
class Webhook {
    private val inner: com.standardwebhooks.Webhook

    @Throws(WebhookVerificationException::class)
    fun verify(payload: String?, headers: HttpHeaders) {
        var msgId = headers.firstValue(SVIX_MSG_ID_KEY)
        var msgSignature = headers.firstValue(SVIX_MSG_SIGNATURE_KEY)
        var msgTimestamp = headers.firstValue(SVIX_MSG_TIMESTAMP_KEY)
        if (msgId.isEmpty || msgSignature.isEmpty || msgTimestamp.isEmpty) {
            // fallback to unbranded
            msgId = headers.firstValue(UNBRANDED_MSG_ID_KEY)
            msgSignature = headers.firstValue(UNBRANDED_MSG_SIGNATURE_KEY)
            msgTimestamp = headers.firstValue(UNBRANDED_MSG_TIMESTAMP_KEY)
        }

        val standardHeaders = mutableMapOf<String, List<String>>()
        msgId.ifPresent { standardHeaders[UNBRANDED_MSG_ID_KEY] = listOf(it) }
        msgSignature.ifPresent { standardHeaders[UNBRANDED_MSG_SIGNATURE_KEY] = listOf(it) }
        msgTimestamp.ifPresent { standardHeaders[UNBRANDED_MSG_TIMESTAMP_KEY] = listOf(it) }

        try {
            inner.verify(payload, standardHeaders)
        } catch (e: com.standardwebhooks.exceptions.WebhookVerificationException) {
            throw WebhookVerificationException(e.message ?: "Webhook verification failed")
        }
    }

    @Throws(WebhookSigningException::class)
    fun sign(msgId: String?, timestamp: Long, payload: String?): String {
        return try {
            inner.sign(msgId, timestamp, payload)
        } catch (e: com.standardwebhooks.exceptions.WebhookSigningException) {
            throw WebhookSigningException(e)
        }
    }

    companion object {
        const val SECRET_PREFIX = "whsec_"
        const val SVIX_MSG_ID_KEY = "svix-id"
        const val SVIX_MSG_SIGNATURE_KEY = "svix-signature"
        const val SVIX_MSG_TIMESTAMP_KEY = "svix-timestamp"
        const val UNBRANDED_MSG_ID_KEY = "webhook-id"
        const val UNBRANDED_MSG_SIGNATURE_KEY = "webhook-signature"
        const val UNBRANDED_MSG_TIMESTAMP_KEY = "webhook-timestamp"
    }

    @Throws(EmptyWebhookSecretException::class)
    constructor(secret: String) {
        inner =
            try {
                com.standardwebhooks.Webhook(secret)
            } catch (e: com.standardwebhooks.exceptions.EmptyWebhookSecretException) {
                throw EmptyWebhookSecretException(e.message ?: "Webhook secret should not be empty")
            }
    }

    @Throws(EmptyWebhookSecretException::class)
    constructor(secret: ByteArray) {
        inner =
            try {
                com.standardwebhooks.Webhook(secret)
            } catch (e: com.standardwebhooks.exceptions.EmptyWebhookSecretException) {
                throw EmptyWebhookSecretException(e.message ?: "Webhook secret should not be empty")
            }
    }
}
