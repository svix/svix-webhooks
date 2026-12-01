using System;
using System.Net;
using System.Text;
using Svix.Exceptions;
using StdWebhook = StandardWebhooks.Webhook;
using StdWebhookVerificationException = StandardWebhooks.Exceptions.WebhookVerificationException;

namespace Svix
{
    /// <summary>
    /// Verifies and signs webhooks, delegating to the
    /// <see href="https://github.com/standard-webhooks/standard-webhooks">Standard Webhooks</see>
    /// library. Both the <c>svix-*</c> and the unbranded <c>webhook-*</c> headers are accepted.
    /// </summary>
    public sealed class Webhook
    {
        internal static readonly UTF8Encoding SafeUTF8Encoding = new UTF8Encoding(false, true);
        internal const string SVIX_ID_HEADER_KEY = "svix-id";
        internal const string SVIX_SIGNATURE_HEADER_KEY = "svix-signature";
        internal const string SVIX_TIMESTAMP_HEADER_KEY = "svix-timestamp";
        internal const string UNBRANDED_ID_HEADER_KEY = "webhook-id";
        internal const string UNBRANDED_SIGNATURE_HEADER_KEY = "webhook-signature";
        internal const string UNBRANDED_TIMESTAMP_HEADER_KEY = "webhook-timestamp";

        private readonly StdWebhook inner;

        public Webhook(string key)
        {
            try
            {
                this.inner = new StdWebhook(key);
            }
            catch (StandardWebhooks.Exceptions.EmptyWebhookSecretException)
            {
                throw new EmptyWebhookSecretException("Missing webhook secret");
            }
        }

        public Webhook(byte[] key)
        {
            if (key == null || key.Length == 0)
            {
                throw new EmptyWebhookSecretException("Missing webhook secret");
            }

            this.inner = new StdWebhook(key);
        }

        public void Verify(ReadOnlySpan<char> payload, WebHeaderCollection headers)
        {
            if (payload == null)
            {
                throw new ArgumentNullException(nameof(payload));
            }
            if (headers == null)
            {
                throw new ArgumentNullException(nameof(headers));
            }

            Verify(payload, headers.Get);
        }

        public void Verify(ReadOnlySpan<char> payload, Func<string?, string?> headersProvider)
        {
            if (payload == null)
            {
                throw new ArgumentNullException(nameof(payload));
            }
            if (headersProvider == null)
            {
                throw new ArgumentNullException(nameof(headersProvider));
            }

            string? msgId = headersProvider(SVIX_ID_HEADER_KEY);
            string? msgSignature = headersProvider(SVIX_SIGNATURE_HEADER_KEY);
            string? msgTimestamp = headersProvider(SVIX_TIMESTAMP_HEADER_KEY);

            if (
                string.IsNullOrEmpty(msgId)
                || string.IsNullOrEmpty(msgSignature)
                || string.IsNullOrEmpty(msgTimestamp)
            )
            {
                msgId = headersProvider(UNBRANDED_ID_HEADER_KEY);
                msgSignature = headersProvider(UNBRANDED_SIGNATURE_HEADER_KEY);
                msgTimestamp = headersProvider(UNBRANDED_TIMESTAMP_HEADER_KEY);
            }

            var standardHeaders = new WebHeaderCollection();
            if (!string.IsNullOrEmpty(msgId))
                standardHeaders.Set(UNBRANDED_ID_HEADER_KEY, msgId);
            if (!string.IsNullOrEmpty(msgSignature))
                standardHeaders.Set(UNBRANDED_SIGNATURE_HEADER_KEY, msgSignature);
            if (!string.IsNullOrEmpty(msgTimestamp))
                standardHeaders.Set(UNBRANDED_TIMESTAMP_HEADER_KEY, msgTimestamp);

            try
            {
                this.inner.Verify(payload.ToString(), standardHeaders);
            }
            catch (StdWebhookVerificationException e)
            {
                throw new WebhookVerificationException(e.Message, e);
            }
        }

        public string Sign(
            ReadOnlySpan<char> msgId,
            DateTimeOffset timestamp,
            ReadOnlySpan<char> payload
        )
        {
            return this.inner.Sign(msgId.ToString(), timestamp, payload.ToString());
        }
    }
}
