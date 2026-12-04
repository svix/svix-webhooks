using System;
using System.Collections.Generic;
using Xunit;

namespace Svix.Tests;

public class ServerUrlValidationTests
{
    [Theory]
    [InlineData("api.us.svix.com")]
    [InlineData("svix.example.com/some/path")]
    [InlineData("ftp://svix.example.com")]
    [InlineData("not a url")]
    public void SvixOptions_InvalidServerUrl_ThrowsArgumentException(string serverUrl)
    {
        var ex = Assert.Throws<ArgumentException>(() => new SvixOptions(serverUrl));

        Assert.Contains("serverUrl", ex.Message);
        Assert.Contains(serverUrl, ex.Message);
    }

    [Theory]
    [InlineData("https://api.us.svix.com")]
    [InlineData("https://api.us.svix.com/")]
    [InlineData("http://localhost:8071")]
    [InlineData("https://example.com/svix-proxy")]
    public void SvixOptions_ValidServerUrl_IsAccepted(string serverUrl)
    {
        var options = new SvixOptions(serverUrl);

        Assert.Equal(serverUrl, options.ServerUrl);
    }

    [Fact]
    public void SvixOptions_BlankServerUrl_IsTreatedAsUnset()
    {
        Assert.Null(new SvixOptions("   ").ServerUrl);
        Assert.Null(new SvixOptions(null).ServerUrl);
    }

    [Fact]
    public void SvixHttpClient_InvalidServerUrl_ThrowsArgumentException()
    {
        Assert.Throws<ArgumentException>(() =>
            new SvixHttpClient("token", new List<int>(), "ua", "api.us.svix.com")
        );
    }
}
