import Foundation
import Network
import Testing
@testable import ArdiaWeb

@MainActor
@Suite(.serialized) struct ScratchTunnelStallTests {
  static let unauthenticated = "CONNECT public.example:443 HTTP/1.1\r\nHost: public.example:443\r\n\r\n"

  static func authenticated(_ proxy: ResearchProxy) -> String {
    "CONNECT public.example:443 HTTP/1.1\r\nHost: public.example:443\r\nProxy-Authorization: \(proxy.authorizationHeader)\r\n\r\nGET /tunnel HTTP/1.1\r\nHost: public.example\r\nConnection: close\r\n\r\n"
  }

  @Test func oldThreeSecondCutoffUnderAFourSecondStall() async throws {
    let web = try await FakeWeb()
    web.page("public.example/tunnel", "Belem tower")
    let proxy = ResearchProxy(resolve: FakeWeb.names, route: web.route)
    let endpoint = try await proxy.start()
    defer { proxy.stop() }
    proxy.stallQueueForTesting(4)
    let unauthReply = try await Self.cutoffRoundTrip(to: endpoint, send: Self.unauthenticated)
    #expect(unauthReply.hasPrefix("HTTP/1.1 403"))
    proxy.stallQueueForTesting(4)
    let tunnelReply = try await Self.cutoffRoundTrip(to: endpoint, send: Self.authenticated(proxy))
    #expect(tunnelReply.contains("HTTP/1.1 200 Connection Established"))
    #expect(tunnelReply.contains("Belem tower"))
  }

  @Test(.timeLimit(.minutes(1))) func endOfStreamHelperUnderAFourSecondStall() async throws {
    let web = try await FakeWeb()
    web.page("public.example/tunnel", "Belem tower")
    let proxy = ResearchProxy(resolve: FakeWeb.names, route: web.route)
    let endpoint = try await proxy.start()
    defer { proxy.stop() }
    proxy.stallQueueForTesting(4)
    let unauthReply = try await ResearchPageLoaderTests.rawRoundTrip(to: endpoint, send: Self.unauthenticated)
    #expect(unauthReply.hasPrefix("HTTP/1.1 403"))
    proxy.stallQueueForTesting(4)
    let tunnelReply = try await ResearchPageLoaderTests.rawRoundTrip(to: endpoint, send: Self.authenticated(proxy))
    #expect(tunnelReply.contains("HTTP/1.1 200 Connection Established"))
    #expect(tunnelReply.contains("Belem tower"))
  }

  @Test func aRoundTripInAnAlreadyCancelledTaskEndsInsteadOfHanging() async throws {
    let web = try await FakeWeb()
    let proxy = ResearchProxy(resolve: FakeWeb.names, route: web.route)
    let endpoint = try await proxy.start()
    defer { proxy.stop() }
    let started = ContinuousClock.now
    let task = Task { () async throws -> String in
      withUnsafeCurrentTask { $0?.cancel() }
      return try await ResearchPageLoaderTests.rawRoundTrip(to: endpoint, send: Self.unauthenticated)
    }
    let reply = try await task.value
    #expect(reply == "")
    #expect(ContinuousClock.now - started < .seconds(5))
  }

  @Test func cancellingAStalledRoundTripEndsPromptly() async throws {
    let web = try await FakeWeb()
    let proxy = ResearchProxy(resolve: FakeWeb.names, route: web.route)
    let endpoint = try await proxy.start()
    defer { proxy.stop() }
    proxy.stallQueueForTesting(10)
    let task = Task { try await ResearchPageLoaderTests.rawRoundTrip(to: endpoint, send: Self.unauthenticated) }
    try await Task.sleep(for: .seconds(1))
    let started = ContinuousClock.now
    task.cancel()
    let reply = try await task.value
    #expect(reply == "")
    #expect(ContinuousClock.now - started < .seconds(3))
  }

  @Test(.timeLimit(.minutes(1))) func timeLimitEndsAProxyThatNeverAnswers() async throws {
    let web = try await FakeWeb()
    web.page("public.example/tunnel", "Belem tower")
    let proxy = ResearchProxy(resolve: FakeWeb.names, route: web.route)
    let endpoint = try await proxy.start()
    defer { proxy.stop() }
    proxy.stallQueueForTesting(120)
    let unauthReply = try await ResearchPageLoaderTests.rawRoundTrip(to: endpoint, send: Self.unauthenticated)
    #expect(unauthReply.hasPrefix("HTTP/1.1 403"))
    let tunnelReply = try await ResearchPageLoaderTests.rawRoundTrip(to: endpoint, send: Self.authenticated(proxy))
    #expect(tunnelReply.contains("Belem tower"))
  }

  static func cutoffRoundTrip(to endpoint: NWEndpoint, send text: String) async throws -> String {
    let queue = DispatchQueue(label: "ardia.research.test.tunnel.cutoff")
    let connection = NWConnection(to: endpoint, using: .tcp)
    return try await withCheckedThrowingContinuation { continuation in
      let reader = RawRoundTripReader(connection: connection, continuation: continuation)
      queue.asyncAfter(deadline: .now() + 3) { reader.finishWithBuffer() }
      connection.stateUpdateHandler = { state in
        switch state {
        case .ready:
          connection.send(content: Data(text.utf8), completion: .contentProcessed { error in
            if let error { return reader.finish(.failure(error)) }
            reader.readMore()
          })
        case .failed(let error): reader.finish(.failure(error))
        default: break
        }
      }
      connection.start(queue: queue)
    }
  }
}
