// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class AzureServiceBusConfigPatch
    {
        [JsonProperty("namespace")]
        public MaybeUnset<string?> Namespace { get; set; } = MaybeUnset<string?>.Unset();

        public bool ShouldSerializeNamespace() => !Namespace.IsUnset;

        [JsonProperty("queueOrTopic")]
        public string? QueueOrTopic { get; set; } = null;

        public bool ShouldSerializeQueueOrTopic() => QueueOrTopic != null;

        [JsonProperty("auth")]
        public AzureServiceBusAuthIn? Auth { get; set; } = null;

        public bool ShouldSerializeAuth() => Auth != null;

        [JsonProperty("endpointUrl")]
        public MaybeUnset<string?> EndpointUrl { get; set; } = MaybeUnset<string?>.Unset();

        public bool ShouldSerializeEndpointUrl() => !EndpointUrl.IsUnset;

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class AzureServiceBusConfigPatch {\n");
            sb.Append("  Namespace: ").Append(Namespace).Append('\n');
            sb.Append("  QueueOrTopic: ").Append(QueueOrTopic).Append('\n');
            sb.Append("  Auth: ").Append(Auth).Append('\n');
            sb.Append("  EndpointUrl: ").Append(EndpointUrl).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
