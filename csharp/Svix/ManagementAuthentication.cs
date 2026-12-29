// this file is @generated
#nullable enable
using Microsoft.Extensions.Logging;
using Svix.Models;

namespace Svix
{
    public class ManagementAuthentication(SvixClient client)
    {
        readonly SvixClient _client = client;

        public ManagementAuthenticationApiKey ApiKey
        {
            get => new ManagementAuthenticationApiKey(_client);
        }
    }
}
