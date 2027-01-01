<?php

namespace Svix\Tests;

use GuzzleHttp\Client;
use GuzzleHttp\Handler\MockHandler;
use GuzzleHttp\HandlerStack;
use GuzzleHttp\Middleware;
use GuzzleHttp\Psr7\Response;
use GuzzleHttp\Exception\ConnectException;
use GuzzleHttp\Psr7\Request;
use PHPUnit\Framework\TestCase;
use Svix\Api\ApplicationCreateOptions;
use Svix\Api\ApplicationListOptions;
use Svix\Api\BackgroundTaskListOptions;
use Svix\Api\MessageAttemptListByEndpointOptions;
use Svix\Api\MessageListOptions;
use Svix\Models\ApplicationIn;
use Svix\Models\ApplicationPatch;
use Svix\Models\AppPortalAccessIn;
use Svix\Models\BackgroundTaskOut;
use Svix\Models\BackgroundTaskStatus;
use Svix\Models\BackgroundTaskType;
use Svix\Models\ConnectorIn;
use Svix\Models\ConnectorKind;
use Svix\Models\EnvironmentIn;
use Svix\Models\ListResponseApplicationOut;
use Svix\Models\MessageAttemptOut;
use Svix\Models\MessageAttemptTriggerType;
use Svix\Models\MessageIn;
use Svix\Models\MessageStatus;
use Svix\Models\Ordering;
use Svix\Models\ReplayIn;
use Svix\Models\S3ConfigIn;
use Svix\Models\SinkHttpConfigIn;
use Svix\Models\SinkStatus;
use Svix\Models\StatusCodeClass;
use Svix\Models\SinkHttpConfigPatch;
use Svix\Models\StreamSinkIn;
use Svix\Models\StreamSinkInConfig;
use Svix\Models\StreamSinkOut;
use Svix\Models\StreamSinkOutConfig\Http as StreamSinkOutHttp;
use Svix\Models\StreamSinkOutConfig\Poller as StreamSinkOutPoller;
use Svix\Models\StreamSinkPatch;
use Svix\Models\StreamSinkPatchConfig;
use Svix\SvixClient;
use Svix\SvixOptions;
use Svix\Version;

const AppOut = '{"uid":"unique-identifier","name":"My first application","throttleRate":0,"id":"app_1srOrx2ZWZBpBUvZwXKQmoEYga2","createdAt":"2025-08-27T17:43:50+00:00","updatedAt":"2019-08-24T14:15:22Z","metadata":{"property1":"string","property2":"string"}}';
const ListResAppOut = '{"data":[{"uid":"unique-identifier","name":"My first application","throttleRate":0,"id":"app_1srOrx2ZWZBpBUvZwXKQmoEYga2","createdAt":"2025-08-27T17:43:50Z","updatedAt":"2019-08-24T14:15:22Z","metadata":{"property1":"string","property2":"string"}}],"iterator":"iterator","prevIterator":"-iterator","done":true}';
const MsgOut = '{"eventId":"unique-identifier","eventType":"user.signup","payload":{"email":"test@example.com","type":"user.created","username":"test_user"},"channels":["project_123","group_2"],"id":"msg_1srOrx2ZWZBpBUvZwXKQmoEYga2","timestamp":"2019-08-24T14:15:22Z","tags":["project_1337"]}';
const ListResMessageOut = '{"data":[{"eventId":"unique-identifier","eventType":"user.signup","payload":{"email":"test@example.com","type":"user.created","username":"test_user"},"channels":["project_123","group_2"],"id":"msg_1srOrx2ZWZBpBUvZwXKQmoEYga2","timestamp":"2019-08-24T14:15:22Z","tags":["project_1337"]}],"iterator":"iterator","prevIterator":"-iterator","done":true}';
const ListResMessageAttemptOut = '{"data":[{"url":"https://example.com/webhook/","response":"{}","responseStatusCode":200,"responseDurationMs":0,"status":0,"statusText":"success","triggerType":0,"msgId":"msg_1srOrx2ZWZBpBUvZwXKQmoEYga2","endpointId":"ep_1srOrx2ZWZBpBUvZwXKQmoEYga2","id":"atmpt_1srOrx2ZWZBpBUvZwXKQmoEYga2","timestamp":"2025-02-16T21:38:21.977Z","msg":{"eventId":"unique-identifier","eventType":"user.signup","payload":{"email":"test@example.com","type":"user.created","username":"test_user"},"channels":["project_123","group_2"],"id":"msg_1srOrx2ZWZBpBUvZwXKQmoEYga2","timestamp":"2025-02-16T21:38:21.977Z","tags":["project_1337"]}}],"iterator":"iterator","prevIterator":"-iterator","done":true}';
const ListResBackgroundTaskOut = '{"data":[{"data":{},"id":"qtask_1srOrx2ZWZBpBUvZwXKQmoEYga2","status":"running","task":"endpoint.replay","updatedAt":"2025-03-03T03:03:03.000000Z"}],"iterator":"iterator","prevIterator":"-iterator","done":true}';
const BackgroundTaskOut = '{"data":{},"id":"qtask_1srOrx2ZWZBpBUvZwXKQmoEYga2","status":"finished","task":"application.stats","updatedAt":"2025-03-03T03:03:03.000000Z"}';
const MessageAttemptOut = '{"url":"https://example.com/webhook/","response":"{}","responseStatusCode":200,"responseDurationMs":50,"status":2,"triggerType":1,"msgId":"msg_1srOrx2ZWZBpBUvZwXKQmoEYga2","endpointId":"ep_1srOrx2ZWZBpBUvZwXKQmoEYga2","id":"atmpt_1srOrx2ZWZBpBUvZwXKQmoEYga2","timestamp":"2025-02-16T21:38:21.977Z"}';
const ConnectorOut = '{"id":"conn_1srOrx2ZWZBpBUvZwXKQmoEYga2","name":"Test Connector","kind":"Slack","logo":"test-logo","transformation":"test-transformation","description":"Test description"}';
const IntegrationOut = '{"id":"integ_1srOrx2ZWZBpBUvZwXKQmoEYga2","name":"Test Integration"}';
const MessageOut = '{"eventId":"unique-identifier","eventType":"user.signup","payload":{"email":"test@example.com","type":"user.created","username":"test_user"},"channels":["project_123","group_2"],"id":"msg_1srOrx2ZWZBpBUvZwXKQmoEYga2","timestamp":"2019-08-24T14:15:22Z","tags":["project_1337"]}';
const ReplayOut = '{"id":"qtask_1srOrx2ZWZBpBUvZwXKQmoEYga2","status":"running","task":"endpoint.replay","updatedAt":"2025-03-03T03:03:03.000000Z"}';
const AppPortalAccessOut = '{"url": "https://app.svix.com/login#key=eyJhcHBJZCI6ICJhcHBfMXRSdFl","token": "appsk_kV3ts5tKPNJN4Dl25cMTfUNdmabxbX0O"}';
const StreamSinkHttpOut = '{"id":"sink_1srOrx2ZWZBpBUvZwXKQmoEYga2","uid":"my-sink","status":"enabled","currentIterator":"eyJvZmZzZXQiOjB9","createdAt":"2019-08-24T14:15:22Z","updatedAt":"2019-08-24T14:15:22Z","batchSize":100,"maxWaitSecs":10,"metadata":{},"type":"http","config":{"url":"https://example.com/webhook","headers":{"headers":{},"sensitive":[]}}}';
const StreamSinkPollerOut = '{"id":"sink_1srOrx2ZWZBpBUvZwXKQmoEYga2","status":"enabled","currentIterator":"eyJvZmZzZXQiOjB9","createdAt":"2019-08-24T14:15:22Z","updatedAt":"2019-08-24T14:15:22Z","batchSize":100,"maxWaitSecs":10,"metadata":{},"type":"poller","config":{}}';
const StreamSinkPollerOutNoConfig = '{"id":"sink_1srOrx2ZWZBpBUvZwXKQmoEYga2","status":"enabled","currentIterator":"eyJvZmZzZXQiOjB9","createdAt":"2019-08-24T14:15:22Z","updatedAt":"2019-08-24T14:15:22Z","batchSize":100,"maxWaitSecs":10,"metadata":{},"type":"poller"}';
const StreamSinkPollerOutNullConfig = '{"id":"sink_1srOrx2ZWZBpBUvZwXKQmoEYga2","status":"enabled","currentIterator":"eyJvZmZzZXQiOjB9","createdAt":"2019-08-24T14:15:22Z","updatedAt":"2019-08-24T14:15:22Z","batchSize":100,"maxWaitSecs":10,"metadata":{},"type":"poller","config":null}';


class MockTest extends TestCase
{
    private array $requestHistory = [];
    private MockHandler $mockHandler;
    private Client $httpClient;

    protected function setUp(): void
    {
        $this->requestHistory = [];
        $this->mockHandler = new MockHandler();

        $handlerStack = HandlerStack::create($this->mockHandler);

        // Add history middleware to capture all requests
        $handlerStack->push(Middleware::history($this->requestHistory));

        $this->httpClient = new Client(['handler' => $handlerStack]);
    }

    public function testMsgCreate(): void
    {
        $this->mockHandler->append(new Response(200, [], MsgOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);


        $svx->message->create(
            "app",
            MessageIn::create("event-type", ['id' => 'one', 'value' => 'value1'])
        );

        $req = $this->requestHistory[0]['request'];
        $rawBody = $req->getBody()->getContents();
        $this->assertEquals('{"eventType":"event-type","payload":{"id":"one","value":"value1"}}', $rawBody);
    }

    public function testBasicHeaders(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResAppOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);


        $svx->application->list();

        $getReq = $this->requestHistory[0]['request'];
        $this->assertMatchesRegularExpression(
            '/^svix-libs\/[0-9.]+(-[a-z]+.[0-9]+)?\/php php\/[0-9.]+ [^ ]+\/[^ ]+$/',
            $getReq->getHeaderLine('User-Agent')
        );
        $this->assertEquals('Bearer super_secret', $getReq->getHeaderLine('Authorization'));
        $this->assertIsString($getReq->getHeaderLine('svix-req-id'));
    }

    public function testIdempotencyKey(): void
    {
        $this->mockHandler->append(new Response(200, [], AppOut), new Response(200, [], AppOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        // first request auto generated idempotency-key
        $svx->application->create(ApplicationIn::create("asd"));
        // second req user specified key
        $svx->application->create(ApplicationIn::create("asd"), new ApplicationCreateOptions("test-key"));

        $req1 = $this->requestHistory[0]['request'];
        $req2 = $this->requestHistory[1]['request'];

        $this->assertStringStartsWith("auto_", $req1->getHeaderLine('idempotency-key'));
        $this->assertEquals("test-key", $req2->getHeaderLine('idempotency-key'));
    }

    public function testDateInQueryParam(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResMessageAttemptOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        // first request auto generated idempotency-key
        $svx->messageAttempt->listByEndpoint(
            'app',
            'endp',
            new MessageAttemptListByEndpointOptions(
                channel: 'asd',
                after: new \DateTimeImmutable('2025-08-27T17:43:50+00:00'),
                eventTypes: ['ev1', 'eventtype-2']
            )
        );

        $req1 = $this->requestHistory[0]['request'];
        $query = $req1->getUri()->getQuery();
        // channel=asd&after=2025-08-27T17:43:50+00:00&event_types=ev1,eventtype-2
        $this->assertEquals('channel=asd&after=2025-08-27T17%3A43%3A50%2B00%3A00&with_content=false&expanded_statuses=true&event_types=ev1%2Ceventtype-2', $query);
    }

    public function testDateSerialization(): void
    {
        $this->mockHandler->append(new Response(200, [], ReplayOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->endpoint->replayMissing('app', 'endp', ReplayIn::create(
            new \DateTimeImmutable('2025-08-27T17:43:50+00:00'),
        ));


        $req1 = $this->requestHistory[0]['request'];
        $body = $req1->getBody()->getContents();
        $this->assertEquals('{"since":"2025-08-27T17:43:50+00:00"}', $body);
    }

    public function testDateDeserialization(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResAppOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $apps = $svx->application->list();
        $createdAt = $apps->data[0]->createdAt->getTimestamp();
        $this->assertEquals(1756316630, $createdAt);
    }


    public function testCorrectContentTypeHeader(): void
    {
        $this->mockHandler->append(
            new Response(200, [], ListResAppOut),
            new Response(200, [], AppOut),
            new Response(200, [], AppOut),
            new Response(200, [], AppOut)
        );

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        // GET
        $svx->application->list();
        // POST
        $svx->application->create(ApplicationIn::create('asd'));
        // PUT
        $svx->application->upsert('app_id', ApplicationIn::create('asd'));
        // PATCH
        $svx->application->patch('app_id', ApplicationPatch::create()->withName('asd'));



        $getReq = $this->requestHistory[0]['request'];
        $postReq = $this->requestHistory[1]['request'];
        $putReq = $this->requestHistory[2]['request'];
        $patchReq = $this->requestHistory[3]['request'];


        $this->assertFalse($getReq->hasHeader('content-type'));
        $this->assertEquals('application/json', $postReq->getHeaderLine('content-type'));
        $this->assertEquals('application/json', $putReq->getHeaderLine('content-type'));
        $this->assertEquals('application/json', $patchReq->getHeaderLine('content-type'));
    }

    public function testEnumAsQueryParam(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResAppOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->application->list(new ApplicationListOptions(
            limit: 10,
            order: Ordering::DESCENDING
        ));

        $req = $this->requestHistory[0]['request'];
        $query = $req->getUri()->getQuery();
        $this->assertEquals('limit=10&order=descending', $query);
    }

    public function testEmptyListResponseOutWithNullIteratorDeserializesCorrectly(): void
    {
        $this->mockHandler->append(new Response(200, [], '{"data":[],"iterator":null,"prevIterator":null,"done":true}'));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $response = $svx->application->list();

        $this->assertInstanceOf(ListResponseApplicationOut::class, $response);
        $this->assertSame([], $response->data);
        $this->assertNull($response->iterator);
        $this->assertNull($response->prevIterator);
        $this->assertTrue($response->done);
    }

    public function testListResponseOutWithoutIteratorThrows(): void
    {
        $this->expectException(\InvalidArgumentException::class);
        $this->expectExceptionMessage('missing required field `iterator`');

        ListResponseApplicationOut::fromJson('{"data":[],"done":true}');
    }

    public function testListResponseOutWithNullDoneThrows(): void
    {
        $this->expectException(\InvalidArgumentException::class);
        $this->expectExceptionMessage("Required field 'done'");

        ListResponseApplicationOut::fromJson('{"data":[],"iterator":null,"done":null}');
    }

    public function testEnvironmentOutWithNullSettingsDeserializesCorrectly(): void
    {
        $env = \Svix\Models\EnvironmentOut::fromJson(
            '{"createdAt":"2025-08-27T17:43:50Z","eventTypes":[],"settings":null,"connectors":[]}'
        );

        $this->assertNull($env->settings);
    }

    public function testListResponseOutDeserializesCorrectly(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResAppOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $response = $svx->application->list();

        $this->assertInstanceOf(ListResponseApplicationOut::class, $response);
        $this->assertEquals('iterator', $response->iterator);
        $this->assertEquals('-iterator', $response->prevIterator);
        $this->assertTrue($response->done);


        $this->assertCount(1, $response->data);

        $app = $response->data[0];
        $this->assertEquals('unique-identifier', $app->uid);
        $this->assertEquals('My first application', $app->name);
        $this->assertEquals(0, $app->throttleRate);
        $this->assertEquals('app_1srOrx2ZWZBpBUvZwXKQmoEYga2', $app->id);

        $this->assertInstanceOf(\DateTimeImmutable::class, $app->createdAt);
        $this->assertInstanceOf(\DateTimeImmutable::class, $app->updatedAt);
        $this->assertEquals('2025-08-27T17:43:50+00:00', $app->createdAt->format('c'));
        $this->assertEquals('2019-08-24T14:15:22+00:00', $app->updatedAt->format('c'));

        $this->assertIsArray($app->metadata);
        $this->assertEquals('string', $app->metadata['property1']);
        $this->assertEquals('string', $app->metadata['property2']);
    }

    public function testStringEnumAsQueryParam(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResBackgroundTaskOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->backgroundTask->list(new BackgroundTaskListOptions(
            status: BackgroundTaskStatus::RUNNING,
            task: BackgroundTaskType::ENDPOINT_REPLAY
        ));

        $req = $this->requestHistory[0]['request'];
        $query = $req->getUri()->getQuery();
        $this->assertEquals('status=running&task=endpoint.replay', $query);
    }

    public function testIntegerEnumAsQueryParam(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResMessageAttemptOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->messageAttempt->listByEndpoint(
            'app_id',
            'endpoint_id',
            new MessageAttemptListByEndpointOptions(
                status: MessageStatus::SUCCESS,
                statusCodeClass: StatusCodeClass::CODE2XX
            )
        );

        $req = $this->requestHistory[0]['request'];
        $query = $req->getUri()->getQuery();
        $this->assertEquals('status=0&status_code_class=200&with_content=false&expanded_statuses=true', $query);
    }

    public function testStringEnumBodySerialization(): void
    {
        $this->mockHandler->append(new Response(200, []));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);


        $connectorIn = ConnectorIn::create('test-logo', 'Test Connector', 'test-transformation')
            ->withKind(ConnectorKind::SLACK)
            ->withDescription('Test description');


        $environmentIn = EnvironmentIn::create()->withConnectors([$connectorIn]);

        $svx->environment->import($environmentIn);


        $req = $this->requestHistory[0]['request'];
        $requestBody = $req->getBody()->getContents();
        $this->assertStringContainsString('"kind":"Slack"', $requestBody);

        $this->mockHandler->append(new Response(200, [], BackgroundTaskOut));
        $backgroundTask = $svx->backgroundTask->get('qtask_1srOrx2ZWZBpBUvZwXKQmoEYga2');

        $this->assertInstanceOf(BackgroundTaskOut::class, $backgroundTask);
        $this->assertEquals(BackgroundTaskStatus::FINISHED, $backgroundTask->status);
        $this->assertEquals(BackgroundTaskType::APPLICATION_STATS, $backgroundTask->task);
    }

    public function testIntegerEnumBodySerialization(): void
    {
        // Test integer enum deserialization from response body
        $this->mockHandler->append(new Response(200, [], ListResMessageAttemptOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $attemptList = $svx->messageAttempt->listByEndpoint('app_id', 'endpoint_id');
        $messageAttempt = $attemptList->data[0];

        $this->assertInstanceOf(MessageAttemptOut::class, $messageAttempt);
        $this->assertEquals(MessageStatus::SUCCESS, $messageAttempt->status);
        $this->assertEquals(MessageAttemptTriggerType::SCHEDULED, $messageAttempt->triggerType);

        $this->mockHandler->append(new Response(200, [], MessageOut));
    }

    public function testApplicationPatch(): void
    {
        $this->mockHandler->append(new Response(200, [], AppOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $applicationPatch = ApplicationPatch::create()
            ->withName('Updated Application Name')
            ->withThrottleRate(null);

        $svx->application->patch('app_1srOrx2ZWZBpBUvZwXKQmoEYga2', $applicationPatch);

        $req = $this->requestHistory[0]['request'];
        $requestBody = $req->getBody()->getContents();

        $this->assertEquals('PATCH', $req->getMethod());

        $this->assertEquals('{"name":"Updated Application Name","throttleRate":null}', $requestBody);
    }

    public function testOctothorpeInUrlQuery(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResMessageOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->message->list('app_123', new MessageListOptions(
            tag: 'test#test'
        ));

        $req = $this->requestHistory[0]['request'];
        $query = $req->getUri()->getQuery();

        // Verify that # is properly URL encoded as %23
        $this->assertStringContainsString('tag=test%23test', $query);
    }

    public function testServerUrlAutoDetection(): void
    {
        $this->mockHandler->append(new Response(200, [], ListResAppOut));
        $svxUs = new \Svix\Svix("token.part.us", httpClient: $this->httpClient);
        $svxUs->application->list();
        $usRequest = $this->requestHistory[0]['request'];
        $this->assertEquals('https://api.us.svix.com/api/v1/app', $usRequest->getUri()->__toString());

        $this->requestHistory = [];
        $this->mockHandler->append(new Response(200, [], ListResAppOut));
        $svxEu = new \Svix\Svix("token.part.eu", httpClient: $this->httpClient);
        $svxEu->application->list();
        $euRequest = $this->requestHistory[0]['request'];
        $this->assertEquals('https://api.eu.svix.com/api/v1/app', $euRequest->getUri()->__toString());

        $this->requestHistory = [];
        $this->mockHandler->append(new Response(200, [], ListResAppOut));
        $svxDefault = new \Svix\Svix("token.part.unknown", httpClient: $this->httpClient);
        $svxDefault->application->list();
        $defaultRequest = $this->requestHistory[0]['request'];
        $this->assertEquals('https://api.svix.com/api/v1/app', $defaultRequest->getUri()->__toString());

        $this->requestHistory = [];
        $this->mockHandler->append(new Response(200, [], ListResAppOut));
        $options = new \Svix\SvixOptions(serverUrl: 'https://custom.svix.com');
        $svxCustom = new \Svix\Svix("token.part.us", $options, $this->httpClient);
        $svxCustom->application->list();
        $customRequest = $this->requestHistory[0]['request'];
        $this->assertEquals('https://custom.svix.com/api/v1/app', $customRequest->getUri()->__toString());
    }

    public function testServerUrlTrailingSlashesAreStripped(): void
    {
        $cases = [
            'https://custom.svix.com/' => 'https://custom.svix.com/api/v1/app',
            'https://custom.svix.com///' => 'https://custom.svix.com/api/v1/app',
            'https://custom.svix.com/prefix/' => 'https://custom.svix.com/prefix/api/v1/app',
            'https://custom.svix.com/prefix' => 'https://custom.svix.com/prefix/api/v1/app',
        ];

        foreach ($cases as $serverUrl => $expectedUrl) {
            $this->requestHistory = [];
            $this->mockHandler->append(new Response(200, [], ListResAppOut));
            $svx = new \Svix\Svix("token.part.us", new SvixOptions(serverUrl: $serverUrl), $this->httpClient);
            $svx->application->list();
            $this->assertEquals(
                $expectedUrl,
                $this->requestHistory[0]['request']->getUri()->__toString(),
                "server url {$serverUrl}"
            );
        }
    }

    public function testRetryOn500Response(): void
    {
        // Queue 3 x 500 responses to trigger retries, then a final 500 that should throw
        $this->mockHandler->append(
            new Response(500, [], '{"error": "Internal Server Error"}'),
            new Response(500, [], '{"error": "Internal Server Error"}'),
            new Response(500, [], '{"error": "Internal Server Error"}')
        );

        $svx = new \Svix\Svix("super_secret", new SvixOptions(debug: true), httpClient: $this->httpClient);

        // Expect an ApiException to be thrown after all retries are exhausted
        $this->expectException(\Svix\Exception\ApiException::class);
        $this->expectExceptionCode(500);

        try {
            $svx->application->list();
        } catch (\Svix\Exception\ApiException $e) {
            // Verify that exactly 3 requests were made (1 initial + 2 retries)
            $this->assertCount(3, $this->requestHistory, 'Expected exactly 3 requests (1 initial + 2 retries)');

            // Verify all requests were to the same endpoint
            foreach ($this->requestHistory as $index => $transaction) {
                $request = $transaction['request'];
                $this->assertEquals('GET', $request->getMethod(), "Request $index should be GET");
                $this->assertStringContainsString('/api/v1/app', $request->getUri()->getPath(), "Request $index should be to /api/v1/app");
            }

            // Re-throw the exception to satisfy the expectException assertion
            throw $e;
        }
    }

    public function testHttp408RequestTimeoutIsRetriedAndLaterSuccessIsReturned(): void
    {
        $this->mockHandler->append(
            new Response(408, [], '{"code":"REQUEST_TIMEOUT","detail":"Timed out reading request body after 9001s"}'),
            new Response(200, [], MsgOut)
        );

        $svx = new \Svix\Svix("super_secret", new SvixOptions(debug: true), httpClient: $this->httpClient);
        $svx->message->create("app_id", MessageIn::create("event-type", ["id" => "one"]));

        $this->assertCount(2, $this->requestHistory);
        $this->assertEquals('1', $this->requestHistory[1]['request']->getHeaderLine('svix-retry-count'));
    }

    public function testHttp423LockedIsRetriedAndLaterSuccessIsReturned(): void
    {
        $this->mockHandler->append(
            new Response(423, [], '{"code":"locked","detail":"Locked"}'),
            new Response(200, [], MsgOut)
        );

        $svx = new \Svix\Svix("super_secret", new SvixOptions(debug: true), httpClient: $this->httpClient);
        $svx->message->create("app_id", MessageIn::create("event-type", ["id" => "one"]));

        $this->assertCount(2, $this->requestHistory);
        $this->assertEquals('1', $this->requestHistory[1]['request']->getHeaderLine('svix-retry-count'));
    }

    public function testHttp409ConflictIsNotRetried(): void
    {
        $this->mockHandler->append(
            new Response(409, [], '{"code":"conflict","detail":"Conflict"}'),
            new Response(200, [], MsgOut)
        );

        $svx = new \Svix\Svix("super_secret", new SvixOptions(debug: true), httpClient: $this->httpClient);
        try {
            $svx->message->create("app_id", MessageIn::create("event-type", ["id" => "one"]));
            $this->fail('expected ApiException');
        } catch (\Svix\Exception\ApiException $e) {
            $this->assertEquals(409, $e->getCode());
        }
        $this->assertCount(1, $this->requestHistory);
    }

    public function testRetryOnConnectionError(): void
    {
        // Guzzle raises ConnectException for timeouts, DNS failures, refused connections, etc.
        $this->mockHandler->append(
            new ConnectException('cURL error 28: Operation timed out', new Request('GET', '/api/v1/app')),
            new Response(200, [], ListResAppOut)
        );

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $response = $svx->application->list();

        $this->assertInstanceOf(ListResponseApplicationOut::class, $response);
        $this->assertCount(2, $this->requestHistory, 'Expected exactly 2 requests (1 initial + 1 retry)');
    }

    public function testConnectionErrorThrownAfterRetriesExhausted(): void
    {
        $this->mockHandler->append(
            new ConnectException('cURL error 28: Operation timed out', new Request('GET', '/api/v1/app')),
            new ConnectException('cURL error 28: Operation timed out', new Request('GET', '/api/v1/app')),
            new ConnectException('cURL error 28: Operation timed out', new Request('GET', '/api/v1/app'))
        );

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        try {
            $svx->application->list();
            $this->fail('Expected an ApiException');
        } catch (\Svix\Exception\ApiException $e) {
            $this->assertEquals(0, $e->status_code);
            $this->assertStringContainsString('Operation timed out', $e->body);
        }
        $this->assertCount(3, $this->requestHistory, 'Expected exactly 3 requests (1 initial + 2 retries)');
    }

    public function testConnectionErrorIsRetriedWithDebugEnabled(): void
    {
        // There is no response to log when the connection itself fails
        $this->mockHandler->append(
            new ConnectException('cURL error 28: Operation timed out', new Request('GET', '/api/v1/app')),
            new Response(200, [], ListResAppOut)
        );

        $svx = new \Svix\Svix("super_secret", new SvixOptions(debug: true), httpClient: $this->httpClient);

        $response = $svx->application->list();

        $this->assertInstanceOf(ListResponseApplicationOut::class, $response);
        $this->assertCount(2, $this->requestHistory, 'Expected exactly 2 requests (1 initial + 1 retry)');
    }

    public function testNumRetriesOption(): void
    {
        $this->assertSame(1, $this->countAttempts(new SvixOptions(numRetries: 0)));
        $this->assertSame(5, $this->countAttempts(new SvixOptions(numRetries: 4)));
    }

    public function testRetryScheduleOption(): void
    {
        $this->assertSame(1, $this->countAttempts(new SvixOptions(retryScheduleMs: [])));
        $this->assertSame(4, $this->countAttempts(new SvixOptions(retryScheduleMs: [1, 1, 1])));
        // The schedule takes precedence over numRetries
        $this->assertSame(2, $this->countAttempts(new SvixOptions(numRetries: 4, retryScheduleMs: [1])));
    }

    private function countAttempts(SvixOptions $options): int
    {
        $this->requestHistory = [];
        $this->mockHandler->reset();
        $this->mockHandler->append(...array_fill(0, 10, new Response(500, [], '{}')));

        $svx = new \Svix\Svix("super_secret", $options, httpClient: $this->httpClient);

        try {
            $svx->application->list();
            $this->fail('Expected ApiException');
        } catch (\Svix\Exception\ApiException $e) {
            $this->assertEquals(500, $e->status_code);
        }

        return count($this->requestHistory);
    }

    public function testEmptyAppPortalAccessInBody(): void
    {
        $this->mockHandler->append(new Response(200, [], AppPortalAccessOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $emptyAppPortalAccess = AppPortalAccessIn::create();

        $svx->authentication->appPortalAccess('app_123', $emptyAppPortalAccess);

        $req = $this->requestHistory[0]['request'];
        $rawBody = $req->getBody()->getContents();

        $this->assertEquals('{}', $rawBody);
    }

    public function testGetOrCreate(): void
    {
        $this->mockHandler->append(new Response(200, [], AppOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->application->getOrCreate(ApplicationIn::create("asd"));

        $req = $this->requestHistory[0]['request'];

        $this->assertEquals('get_if_exists=true', $req->getUri()->getQuery());
    }


    public function testMessageInRaw(): void
    {
        $this->mockHandler->append(new Response(200, [], MessageOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->message->create("app_1", MessageIn::createRaw("user.signup", "<xml> not json</xml>"));

        $req = $this->requestHistory[0]['request'];
        $rawBody = $req->getBody()->getContents();

        $this->assertEquals('{"eventType":"user.signup","payload":{},"transformationsParams":{"rawPayload":"<xml> not json<\/xml>"}}', $rawBody);
    }

    public function testWithTransformationsParamsMerges(): void
    {
        $this->mockHandler->append(new Response(200, [], MessageOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $msg = MessageIn::createRaw("user.signup", "<xml> not json</xml>")
            ->withTransformationsParams(['newParam' => 'newValue', 'rawPayload' => 'overwritten']);

        $svx->message->create("app_1", $msg);

        $req = $this->requestHistory[0]['request'];
        $rawBody = $req->getBody()->getContents();

        $this->assertEquals('{"eventType":"user.signup","payload":{},"transformationsParams":{"rawPayload":"overwritten","newParam":"newValue"}}', $rawBody);
    }

    public function testWithTransformationsParamsPreservesRawPayload(): void
    {
        $this->mockHandler->append(new Response(200, [], MessageOut));

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $msg = MessageIn::createRaw("user.signup", "<xml> not json</xml>")
            ->withTransformationsParams([
                'headers' => ['content-type' => 'application/xml'],
            ]);

        $svx->message->create("app_1", $msg);

        $req = $this->requestHistory[0]['request'];
        $rawBody = $req->getBody()->getContents();

        $this->assertEquals('{"eventType":"user.signup","payload":{},"transformationsParams":{"rawPayload":"<xml> not json<\/xml>","headers":{"content-type":"application\/xml"}}}', $rawBody);
    }

    public function testStructEnumBodySerialization(): void
    {
        $this->mockHandler->append(
            new Response(200, [], StreamSinkHttpOut),
            new Response(200, [], StreamSinkPollerOut),
            new Response(200, [], StreamSinkHttpOut),
        );

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->streaming->sink->create(
            'stream_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            StreamSinkIn::create(
                StreamSinkInConfig::http(
                    SinkHttpConfigIn::create('https://example.com/webhook')
                        ->withHeaders(['X-Custom' => 'yes'])
                )
            )->withUid('my-sink')
        );

        $svx->streaming->sink->create(
            'stream_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            StreamSinkIn::create(StreamSinkInConfig::poller())
        );

        $svx->streaming->sink->create(
            'stream_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            StreamSinkIn::create(
                StreamSinkInConfig::amazonS3(S3ConfigIn::create('my-bucket')->withRegion('us-east-1'))
            )
        );

        $httpBody = $this->requestHistory[0]['request']->getBody()->getContents();
        $pollerBody = $this->requestHistory[1]['request']->getBody()->getContents();
        $s3Body = $this->requestHistory[2]['request']->getBody()->getContents();

        $this->assertEquals(
            '{"type":"http","config":{"url":"https:\/\/example.com\/webhook","headers":{"X-Custom":"yes"}},"uid":"my-sink"}',
            $httpBody
        );
        $this->assertEquals('{"type":"poller","config":{}}', $pollerBody);
        $this->assertEquals(
            '{"type":"amazonS3","config":{"bucket":"my-bucket","region":"us-east-1"}}',
            $s3Body
        );
    }

    public function testStructEnumBodyDeserialization(): void
    {
        $this->mockHandler->append(
            new Response(200, [], StreamSinkHttpOut),
            new Response(200, [], StreamSinkPollerOut),
        );

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $httpSink = $svx->streaming->sink->get(
            'stream_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            'sink_1srOrx2ZWZBpBUvZwXKQmoEYga2'
        );
        $this->assertInstanceOf(StreamSinkOut::class, $httpSink);
        $this->assertEquals('sink_1srOrx2ZWZBpBUvZwXKQmoEYga2', $httpSink->id);
        $this->assertEquals('my-sink', $httpSink->uid);
        $this->assertEquals(SinkStatus::ENABLED, $httpSink->status);
        $this->assertInstanceOf(StreamSinkOutHttp::class, $httpSink->config);
        $this->assertEquals('https://example.com/webhook', $httpSink->config->http->url);

        $pollerSink = $svx->streaming->sink->get(
            'stream_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            'sink_1srOrx2ZWZBpBUvZwXKQmoEYga2'
        );
        $this->assertInstanceOf(StreamSinkOutPoller::class, $pollerSink->config);
    }

    public function testStructEnumPatchOmitsUnsetNulls(): void
    {
        $this->mockHandler->append(
            new Response(200, [], StreamSinkPollerOut),
            new Response(200, [], StreamSinkHttpOut),
            new Response(200, [], StreamSinkPollerOut),
        );

        $svx = new \Svix\Svix("super_secret", httpClient: $this->httpClient);

        $svx->streaming->sink->patch(
            'stream_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            'sink_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            StreamSinkPatch::create(StreamSinkPatchConfig::poller())
        );

        $svx->streaming->sink->patch(
            'stream_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            'sink_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            StreamSinkPatch::create(
                StreamSinkPatchConfig::http(SinkHttpConfigPatch::create())
            )
        );

        $svx->streaming->sink->patch(
            'stream_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            'sink_1srOrx2ZWZBpBUvZwXKQmoEYga2',
            StreamSinkPatch::create(StreamSinkPatchConfig::poller())
                ->withUid(null)
        );

        $pollerBody = $this->requestHistory[0]['request']->getBody()->getContents();
        $httpBody = $this->requestHistory[1]['request']->getBody()->getContents();
        $nullUidBody = $this->requestHistory[2]['request']->getBody()->getContents();

        $this->assertEquals('{"type":"poller","config":{}}', $pollerBody);
        $this->assertEquals('{"type":"http","config":{}}', $httpBody);
        $this->assertEquals('{"type":"poller","config":{},"uid":null}', $nullUidBody);
        $this->assertStringNotContainsString('batchSize', $pollerBody);
        $this->assertStringNotContainsString('status', $pollerBody);
        $this->assertStringNotContainsString('metadata', $pollerBody);
    }

    public function testStructEnumPollerEmptyConfigDeserialization(): void
    {
        $fromEmpty = StreamSinkOut::fromJson(StreamSinkPollerOut);
        $fromMissing = StreamSinkOut::fromJson(StreamSinkPollerOutNoConfig);
        $fromNull = StreamSinkOut::fromJson(StreamSinkPollerOutNullConfig);

        $this->assertInstanceOf(StreamSinkOutPoller::class, $fromEmpty->config);
        $this->assertInstanceOf(StreamSinkOutPoller::class, $fromMissing->config);
        $this->assertInstanceOf(StreamSinkOutPoller::class, $fromNull->config);
    }
}
