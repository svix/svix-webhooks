// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class AzureServiceBusSasAuthIn
    {
        [JsonProperty("sharedAccessKeyName", Required = Required.Always)]
        public required string SharedAccessKeyName { get; set; }

        [JsonProperty("sharedAccessKey", Required = Required.Always)]
        public required string SharedAccessKey { get; set; }

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class AzureServiceBusSasAuthIn {\n");
            sb.Append("  SharedAccessKeyName: ").Append(SharedAccessKeyName).Append('\n');
            sb.Append("  SharedAccessKey: ").Append(SharedAccessKey).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
