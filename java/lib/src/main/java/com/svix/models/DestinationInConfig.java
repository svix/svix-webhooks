// This file is @generated
package com.svix.models;

import com.fasterxml.jackson.annotation.JsonIgnore;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.svix.Utils;

import lombok.*;

import java.util.HashMap;
import java.util.Map;

@ToString
@EqualsAndHashCode
public abstract class DestinationInConfig {
    @JsonIgnore
    public String getVariantName() {
        VariantName annotation = this.getClass().getAnnotation(VariantName.class);
        return annotation != null ? annotation.value() : null;
    }

    public abstract JsonNode toJsonNode();

    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("pollingEndpoint")
    public static class PollingEndpoint extends DestinationInConfig {
        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().createObjectNode();
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("azureBlobStorage")
    public static class AzureBlobStorage extends DestinationInConfig {
        private final AzureBlobStorageConfigIn azureBlobStorage;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(azureBlobStorage);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("otelTracing")
    public static class OtelTracing extends DestinationInConfig {
        private final OtelTracingConfigIn otelTracing;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(otelTracing);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("fifoEndpoint")
    public static class FifoEndpoint extends DestinationInConfig {
        private final FifoEndpointConfigIn fifoEndpoint;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(fifoEndpoint);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("amazonS3")
    public static class AmazonS3 extends DestinationInConfig {
        private final S3ConfigIn amazonS3;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(amazonS3);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("googleCloudStorage")
    public static class GoogleCloudStorage extends DestinationInConfig {
        private final GoogleCloudStorageConfigIn googleCloudStorage;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(googleCloudStorage);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("googleCloudPubSub")
    public static class GoogleCloudPubSub extends DestinationInConfig {
        private final GoogleCloudPubSubConfigIn googleCloudPubSub;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(googleCloudPubSub);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("sqs")
    public static class Sqs extends DestinationInConfig {
        private final SqsConfigIn sqs;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(sqs);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("sns")
    public static class Sns extends DestinationInConfig {
        private final SnsConfigIn sns;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(sns);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("bigQuery")
    public static class BigQuery extends DestinationInConfig {
        private final BigQueryConfigIn bigQuery;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(bigQuery);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("clickhouse")
    public static class Clickhouse extends DestinationInConfig {
        private final ClickhouseConfigIn clickhouse;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(clickhouse);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("eventBridge")
    public static class EventBridge extends DestinationInConfig {
        private final EventBridgeConfigIn eventBridge;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(eventBridge);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("snowflake")
    public static class Snowflake extends DestinationInConfig {
        private final SnowflakeConfigIn snowflake;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(snowflake);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("rabbitMq")
    public static class RabbitMq extends DestinationInConfig {
        private final RabbitMqConfigIn rabbitMq;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(rabbitMq);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("redshift")
    public static class Redshift extends DestinationInConfig {
        private final RedshiftConfigIn redshift;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(redshift);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("postgres")
    public static class Postgres extends DestinationInConfig {
        private final PostgresConfigIn postgres;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(postgres);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("elasticSearch")
    public static class ElasticSearch extends DestinationInConfig {
        private final ElasticSearchConfigIn elasticSearch;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(elasticSearch);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("postHog")
    public static class PostHog extends DestinationInConfig {
        private final PostHogConfigIn postHog;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(postHog);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("segment")
    public static class Segment extends DestinationInConfig {
        private final SegmentSinkConfigIn segment;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(segment);
        }
    }

    @Getter
    @Setter
    @AllArgsConstructor
    @ToString
    @EqualsAndHashCode(callSuper = false)
    @VariantName("azureServiceBus")
    public static class AzureServiceBus extends DestinationInConfig {
        private final AzureServiceBusConfigIn azureServiceBus;

        @Override
        public JsonNode toJsonNode() {
            return Utils.getObjectMapper().valueToTree(azureServiceBus);
        }
    }

    @FunctionalInterface
    private interface TypeFactory {
        DestinationInConfig create(JsonNode config);
    }

    private static final Map<String, TypeFactory> TY_M = new HashMap<>();
    private static final ObjectMapper m = Utils.getObjectMapper();

    static {
        TY_M.put("pollingEndpoint", c -> new PollingEndpoint());
        TY_M.put(
                "azureBlobStorage",
                c -> new AzureBlobStorage(m.convertValue(c, AzureBlobStorageConfigIn.class)));
        TY_M.put("otelTracing", c -> new OtelTracing(m.convertValue(c, OtelTracingConfigIn.class)));
        TY_M.put(
                "fifoEndpoint",
                c -> new FifoEndpoint(m.convertValue(c, FifoEndpointConfigIn.class)));
        TY_M.put("amazonS3", c -> new AmazonS3(m.convertValue(c, S3ConfigIn.class)));
        TY_M.put(
                "googleCloudStorage",
                c -> new GoogleCloudStorage(m.convertValue(c, GoogleCloudStorageConfigIn.class)));
        TY_M.put(
                "googleCloudPubSub",
                c -> new GoogleCloudPubSub(m.convertValue(c, GoogleCloudPubSubConfigIn.class)));
        TY_M.put("sqs", c -> new Sqs(m.convertValue(c, SqsConfigIn.class)));
        TY_M.put("sns", c -> new Sns(m.convertValue(c, SnsConfigIn.class)));
        TY_M.put("bigQuery", c -> new BigQuery(m.convertValue(c, BigQueryConfigIn.class)));
        TY_M.put("clickhouse", c -> new Clickhouse(m.convertValue(c, ClickhouseConfigIn.class)));
        TY_M.put("eventBridge", c -> new EventBridge(m.convertValue(c, EventBridgeConfigIn.class)));
        TY_M.put("snowflake", c -> new Snowflake(m.convertValue(c, SnowflakeConfigIn.class)));
        TY_M.put("rabbitMq", c -> new RabbitMq(m.convertValue(c, RabbitMqConfigIn.class)));
        TY_M.put("redshift", c -> new Redshift(m.convertValue(c, RedshiftConfigIn.class)));
        TY_M.put("postgres", c -> new Postgres(m.convertValue(c, PostgresConfigIn.class)));
        TY_M.put(
                "elasticSearch",
                c -> new ElasticSearch(m.convertValue(c, ElasticSearchConfigIn.class)));
        TY_M.put("postHog", c -> new PostHog(m.convertValue(c, PostHogConfigIn.class)));
        TY_M.put("segment", c -> new Segment(m.convertValue(c, SegmentSinkConfigIn.class)));
        TY_M.put(
                "azureServiceBus",
                c -> new AzureServiceBus(m.convertValue(c, AzureServiceBusConfigIn.class)));
    }

    public static DestinationInConfig fromTypeAndConfig(String type, JsonNode config) {
        TypeFactory factory = TY_M.get(type);
        if (factory == null) {
            throw new IllegalArgumentException("Unknown type: " + type);
        }
        return factory.create(config);
    }
}
