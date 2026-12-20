import Foundation

extension RelaySyncClient {
  public struct BillingCheckout: Sendable {
    public let sessionID: String
    public let url: String
  }

  public struct EntitlementInfo: Sendable {
    public let active: Bool
    public let inGrace: Bool
    public let status: String
    public let currentPeriodEndMs: Int64?
    public let token: String?
  }

  public func fetchEntitlement() async throws -> EntitlementInfo {
    let body = try JSONSerialization.data(withJSONObject: ["ed25519_pub": publicKeyBase64URL])
    let path = "/v1/chains/\(chainTag)/billing/entitlement"
    let (status, data, retry) = try await signedRequestOnce(method: "POST", path: path, query: "", body: body)
    guard (200...299).contains(status) else {
      throw classifyError(status: status, data: data, retryAfter: retry)
    }
    guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
      throw RelaySyncError.invalidResponse
    }
    let token = (json["token"] as? String).flatMap { $0.isEmpty ? nil : $0 }
    setEntitlementToken(token)
    return EntitlementInfo(
      active: json["active"] as? Bool ?? false,
      inGrace: json["in_grace"] as? Bool ?? false,
      status: json["status"] as? String ?? "none",
      currentPeriodEndMs: (json["current_period_end_ms"] as? NSNumber)?.int64Value,
      token: token
    )
  }

  public func createBillingCheckout() async throws -> BillingCheckout {
    let body = try JSONSerialization.data(withJSONObject: ["ed25519_pub": publicKeyBase64URL])
    let path = "/v1/chains/\(chainTag)/billing/checkout"
    let (status, data, retry) = try await signedRequestOnce(method: "POST", path: path, query: "", body: body)
    guard (200...299).contains(status) else {
      throw classifyError(status: status, data: data, retryAfter: retry)
    }
    guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
      let sessionID = json["session_id"] as? String,
      let url = json["url"] as? String
    else {
      throw RelaySyncError.invalidResponse
    }
    return BillingCheckout(sessionID: sessionID, url: url)
  }

  public func createBillingPortalURL() async throws -> String {
    let body = try JSONSerialization.data(withJSONObject: ["ed25519_pub": publicKeyBase64URL])
    let path = "/v1/chains/\(chainTag)/billing/portal"
    let (status, data, retry) = try await signedRequestOnce(method: "POST", path: path, query: "", body: body)
    guard (200...299).contains(status) else {
      throw classifyError(status: status, data: data, retryAfter: retry)
    }
    guard let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
      let url = json["url"] as? String
    else {
      throw RelaySyncError.invalidResponse
    }
    return url
  }
}
