using System;
using System.Collections.Generic;
using System.Reflection;
using Microsoft.Extensions.Logging.Abstractions;
using Svix.Models;
using Xunit;

namespace Svix.Tests;

public class SvixClientTests
{
    [Fact]
    public void Constructor_WhenCalled_DoesNotNeedLogger()
    {
        var sut = new SvixClient("", new SvixOptions("http://some.url"));

        Assert.NotNull(sut);
    }

    [Fact]
    public void Constructor_WhenCalled_AcceptsLogger()
    {
        var sut = new SvixClient(
            "",
            new SvixOptions("http://some.url"),
            new NullLogger<SvixClient>()
        );

        Assert.NotNull(sut);
    }

    [Theory]
    [InlineData("testsk_x.eu", null, "https://api.eu.svix.com")]
    [InlineData("testsk_x.us", null, "https://api.us.svix.com")]
    [InlineData("testsk_x", null, "https://api.svix.com")]
    [InlineData("testsk_x.eu", "http://some.url", "http://some.url")]
    public void Constructor_WithOptions_UsesTokenRegionWhenServerUrlUnset(
        string token,
        string serverUrl,
        string expected
    )
    {
        var sut = new SvixClient(token, new SvixOptions(serverUrl, timeoutMilliseconds: 30000));

        var actual = typeof(SvixHttpClient)
            .GetField("serverUrl", BindingFlags.Instance | BindingFlags.NonPublic)
            .GetValue(sut.SvixHttpClient);

        Assert.Equal(expected, actual);
    }

    [IgnoreIfClientVarsUnset]
    public void KitchenSink_SeemsToWorkOkay()
    {
        var token = System.Environment.GetEnvironmentVariable("SVIX_TOKEN");
        var url = System.Environment.GetEnvironmentVariable("SVIX_SERVER_URL");
        var client = new SvixClient(token, new SvixOptions(url));

        var app = client.Application.Create(new ApplicationIn { Name = "App1" });
        try
        {
            client.EventType.Create(
                new EventTypeIn { Name = "event.started", Description = "Something started" }
            );
        }
        catch (ApiException e)
        {
            // We expect conflicts, but any other status is an error
            Assert.Equal(409, e.ErrorCode);
        }

        try
        {
            client.EventType.Create(
                new EventTypeIn { Name = "event.ended", Description = "Something started" }
            );
        }
        catch (ApiException e)
        {
            // We expect conflicts, but any other status is an error
            Assert.Equal(409, e.ErrorCode);
        }

        var ep = client.Endpoint.Create(
            app.Id,
            new EndpointIn
            {
                Url = "https://example.svix.com/",
                Channels = new List<string> { "ch0", "ch1" },
            }
        );

        ep.Channels.Sort();
        Assert.Equal(new List<string> { "ch0", "ch1" }, ep.Channels);
        Assert.Null(ep.EventTypes);

        var epPatched = client.Endpoint.Patch(
            app.Id,
            ep.Id,
            new EndpointPatch
            {
                EventTypes = new List<string> { "event.started", "event.ended" },
            }
        );
        epPatched.Channels.Sort();
        epPatched.EventTypes.Sort();
        Assert.Equal(new List<string> { "ch0", "ch1" }, epPatched.Channels);
        Assert.Equal(new List<string> { "event.ended", "event.started" }, epPatched.EventTypes);

        // Should not throw an exception if the serialization code handles empty bodies properly
        client.Endpoint.Delete(app.Id, ep.Id);

        // Test a subresources route
        client.OperationalWebhookEndpoint.Create(
            new OperationalWebhookEndpointIn { Url = "https://example.svix.com/" }
        );

        // Test idempotency key
        uint idempotencyKey = (uint)new Random().NextInt64(0, (long)uint.MaxValue + 1);
        var createOpts = new ApplicationCreateOptions
        {
            IdempotencyKey = idempotencyKey.ToString(),
        };
        var app1 = client.Application.Create(new ApplicationIn { Name = "test app" }, createOpts);
        var app2 = client.Application.Create(new ApplicationIn { Name = "test app" }, createOpts);
        Assert.Equal(app1.Id, app2.Id);

        // Test get or create
        var app3 = client.Application.GetOrCreate(
            new ApplicationIn { Name = "same app", Uid = "test-app-get-or-create-csharp-tests" }
        );
        var app4 = client.Application.GetOrCreate(
            new ApplicationIn { Name = "same app", Uid = "test-app-get-or-create-csharp-tests" }
        );
        Assert.Equal(app3.Id, app4.Id);
        client.Application.Delete(app.Id);
        client.Application.Delete(app2.Id);
        client.Application.Delete(app3.Id);
    }
}
