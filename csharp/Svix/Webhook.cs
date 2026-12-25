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

            // Prefer the svix-* headers when they're all present, otherwise let the library read
            // the unbranded webhook-* ones directly.
            var standardHeaders =
                string.IsNullOrEmpty(msgId)
                || string.IsNullOrEmpty(msgSignature)
                || string.IsNullOrEmpty(msgTimestamp)
                    ? headersProvider
                    : SvixHeadersAsUnbranded(msgId, msgSignature, msgTimestamp);

            try
            {
                this.inner.Verify(payload, standardHeaders);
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
            return this.inner.Sign(msgId, timestamp, payload);
        }

        // In its own method so the closure is only allocated when the svix-* headers are used.
        private static Func<string?, string?> SvixHeadersAsUnbranded(
            string msgId,
            string msgSignature,
            string msgTimestamp
        )
        {
            return name =>
                name switch
                {
                    UNBRANDED_ID_HEADER_KEY => msgId,
                    UNBRANDED_SIGNATURE_HEADER_KEY => msgSignature,
                    UNBRANDED_TIMESTAMP_HEADER_KEY => msgTimestamp,
                    _ => null,
                };
        }
    }
}
