// this file is @generated
using System.Text;
using Newtonsoft.Json;

namespace Svix.Models
{
    public class RotateTokenIn
    {
        [JsonProperty("gracePeriodSeconds")]
        public uint? GracePeriodSeconds { get; set; } = null;

        public override string ToString()
        {
            StringBuilder sb = new StringBuilder();

            sb.Append("class RotateTokenIn {\n");
            sb.Append("  GracePeriodSeconds: ").Append(GracePeriodSeconds).Append('\n');
            sb.Append("}\n");
            return sb.ToString();
        }
    }
}
