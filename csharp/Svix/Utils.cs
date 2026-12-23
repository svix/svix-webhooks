using System;

namespace Svix
{
    internal static class Utils
    {
        internal static string? ValidateServerUrl(string? serverUrl)
        {
            if (string.IsNullOrWhiteSpace(serverUrl))
            {
                return null;
            }

            Uri? uri;
            if (Uri.TryCreate(serverUrl, UriKind.Absolute, out uri))
            {
                if (uri.Scheme == Uri.UriSchemeHttp || uri.Scheme == Uri.UriSchemeHttps)
                {
                    return serverUrl;
                }
            }

            throw new ArgumentException(
                $"serverUrl must be an absolute URL starting with http:// or https://, got '{serverUrl}'",
                nameof(serverUrl)
            );
        }

        internal static string DefaultServerUrlFromToken(string token)
        {
            string[] tokenParts = token.Split('.');
            string region = tokenParts[tokenParts.Length - 1];

            if (region == "us")
            {
                return "https://api.us.svix.com";
            }
            else if (region == "eu")
            {
                return "https://api.eu.svix.com";
            }
            else if (region == "in")
            {
                return "https://api.in.svix.com";
            }
            else if (region == "ca")
            {
                return "https://api.ca.svix.com";
            }
            else if (region == "au")
            {
                return "https://api.au.svix.com";
            }
            else
            {
                return DEFAULT_SERVER_URL;
            }
        }

        internal static string DEFAULT_SERVER_URL = "https://api.svix.com";
    }
}
