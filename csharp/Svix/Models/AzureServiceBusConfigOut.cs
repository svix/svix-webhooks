// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class AzureServiceBusConfigOut
    {
        [JsonProperty("namespace")]
        public string? Namespace { get; set; } = null;

        [JsonProperty("queueOrTopic", Required = Required.Always)]
        public required string QueueOrTopic { get; set; }

        [JsonProperty("auth", Required = Required.Always)]
        public required AzureServiceBusAuthOut Auth { get; set; }

        [JsonProperty("endpointUrl")]
        public string? EndpointUrl { get; set; } = null;

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class AzureServiceBusConfigOut {\n");
            sb.Append("  Namespace: ").Append(Namespace).Append('\n');
            sb.Append("  QueueOrTopic: ").Append(QueueOrTopic).Append('\n');
            sb.Append("  Auth: ").Append(Auth).Append('\n');
            sb.Append("  EndpointUrl: ").Append(EndpointUrl).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
