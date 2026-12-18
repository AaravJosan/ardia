import ArdiaDesign
import ArdiaShell
import SwiftUI

struct BlockingStep: View {
  let isLive: Bool

  @Environment(AppModel.self) private var model
  @Environment(OnboardingController.self) private var controller
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @Environment(\.colorScheme) private var colorScheme
  @Environment(\.onboardingAccent) private var accent

  private static let rows: [(key: OnboardingSettingKey, title: String)] = [
    (.blockingAds, "Block Ads"),
    (.blockingTrackers, "Block Trackers"),
    (.blockingCookieBanners, "Block Cookie Banners"),
  ]

  var body: some View {
    let adsBlocked = controller.binding(for: .blockingAds).wrappedValue
    let trackersBlocked = controller.binding(for: .blockingTrackers).wrappedValue
    let cookiesBlocked = controller.binding(for: .blockingCookieBanners).wrappedValue

    OnboardingPage(
      title: Text("Never see another \(Text("ad").foregroundStyle(RGBA(accent.ink).color))."),
      subtitle: "Trackers and cookie banners too.",
      isLive: isLive
    ) {
      VStack(spacing: Spacing.medium) {
        BlockingLivePreview(
          adsBlocked: adsBlocked,
          trackersBlocked: trackersBlocked,
          cookiesBlocked: cookiesBlocked,
          look: model.spaceLook,
          dark: colorScheme == .dark,
          accent: RGBA(accent.fill).color
        )
        .frame(maxHeight: .infinity)
        .animation(reduceMotion ? nil : Motion.snap.animation, value: adsBlocked)
        .animation(reduceMotion ? nil : Motion.snap.animation, value: trackersBlocked)
        .animation(reduceMotion ? nil : Motion.snap.animation, value: cookiesBlocked)
        OnboardingCard {
          ForEach(Self.rows, id: \.key) { row in
            OnboardingToggleRow(title: row.title, isOn: controller.binding(for: row.key))
            if row.key != Self.rows.last?.key {
              OnboardingDivider()
            }
          }
        }
      }
    } actions: {
      OnboardingPrimaryButton(title: "Continue", action: controller.advance)
    }
  }
}

private struct BlockingLivePreview: View {
  let adsBlocked: Bool
  let trackersBlocked: Bool
  let cookiesBlocked: Bool
  let look: SpaceLook
  let dark: Bool
  let accent: Color

  @Environment(\.glassClarity) private var clarity

  var body: some View {
    let page = dark ? ColorRoles.previewDarkPage.color : Color.white
    let ink = dark ? Color.white : Color.black
    let barGlass = GlassTokens.glass(clarity: clarity, interactive: false, tint: SpaceInk.glassTint(for: look, incognito: false), incognito: false)

    ZStack(alignment: .bottom) {
      VStack(alignment: .leading, spacing: Spacing.tight) {
        HStack {
          Capsule().fill(ink.opacity(0.7)).frame(width: 130, height: 10)
          Spacer()
          if adsBlocked && trackersBlocked && cookiesBlocked {
            Label("Clean", systemImage: "checkmark.shield.fill")
              .textRole(.tiny)
              .fontWeight(.semibold)
              .foregroundStyle(accent)
              .transition(.opacity.combined(with: .scale(scale: 0.9)))
          } else if !trackersBlocked {
            Label("3 trackers", systemImage: "eye.fill")
              .textRole(.tiny)
              .fontWeight(.medium)
              .foregroundStyle(SemanticColor.destructive.scheme.style)
              .transition(.opacity.combined(with: .scale(scale: 0.9)))
          }
        }
        if !adsBlocked {
          HStack(spacing: Spacing.tight) {
            Text("AD")
              .textRole(.tiny)
              .fontWeight(.bold)
              .padding(.horizontal, Spacing.hairline)
              .padding(.vertical, 2)
              .background(ColorRoles.warningInk.style.opacity(0.22), in: .capsule)
            Text("Sponsored banner")
              .textRole(.tiny)
              .foregroundStyle(ink.opacity(0.65))
            Spacer()
          }
          .padding(.horizontal, Spacing.small)
          .padding(.vertical, Spacing.tight)
          .background(ink.opacity(0.08), in: .rect(cornerRadius: Radius.control, style: .continuous))
          .transition(.opacity.combined(with: .scale(scale: 0.95)))
        }
        Capsule().fill(ink.opacity(0.22)).frame(maxWidth: .infinity).frame(height: 8)
        Capsule().fill(ink.opacity(0.16)).frame(maxWidth: 230).frame(height: 8)
        Capsule().fill(ink.opacity(0.12)).frame(maxWidth: 180).frame(height: 8)
        Spacer(minLength: 0)
        if !cookiesBlocked {
          HStack {
            Text("Accept all cookies?")
              .textRole(.tiny)
              .foregroundStyle(ink)
            Spacer()
            Text("Accept")
              .textRole(.tiny)
              .fontWeight(.semibold)
              .foregroundStyle(ink.opacity(0.7))
          }
          .padding(.horizontal, Spacing.small)
          .padding(.vertical, Spacing.tight)
          .background(ink.opacity(0.09), in: .rect(cornerRadius: Radius.control, style: .continuous))
          .transition(.opacity.combined(with: .move(edge: .bottom)))
        }
      }
      .padding(Spacing.page)
      .padding(.bottom, 52)
      .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
      .background(page)

      HStack(spacing: Spacing.tight) {
        Image(systemName: adsBlocked && trackersBlocked ? "shield.fill" : "shield")
          .textRole(.tiny)
          .foregroundStyle(adsBlocked && trackersBlocked ? accent : ink.opacity(0.6))
        Text(verbatim: "news.example.com")
          .textRole(.tiny)
          .fontWeight(.medium)
          .foregroundStyle(ink)
        Spacer()
        Image(systemName: "ellipsis")
          .textRole(.tiny)
          .foregroundStyle(ink.opacity(0.7))
      }
      .padding(.horizontal, Spacing.small)
      .frame(height: 36)
      .clarityGlass(barGlass, clarity: clarity, in: .capsule)
      .padding(.horizontal, Spacing.page)
      .padding(.bottom, Spacing.small)
    }
    .frame(maxWidth: .infinity, minHeight: 190, maxHeight: .infinity)
    .clipShape(.rect(cornerRadius: Radius.sheet, style: .continuous))
    .overlay {
      RoundedRectangle(cornerRadius: Radius.sheet, style: .continuous)
        .strokeBorder(ink.opacity(0.14), lineWidth: 1)
    }
    .shadow(color: OnboardingInk.cardShadow.color, radius: 14, y: 6)
    .accessibilityHidden(true)
  }
}
