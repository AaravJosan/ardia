import ArdiaDesign
import ArdiaShell
import SwiftUI

struct TabsStep: View {
  let isLive: Bool

  @Environment(AppModel.self) private var model
  @Environment(OnboardingController.self) private var controller
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @Environment(\.colorScheme) private var colorScheme
  @Environment(\.onboardingAccent) private var accent

  private static let intervals: [(interval: ArchiveInterval, label: String)] = [
    (.never, "Never"),
    (.twelveHours, "12 h"),
    (.day, "1 day"),
    (.week, "1 week"),
  ]

  var body: some View {
    let isGrid = controller.settings.deckGrid
    let interval = controller.settings.archiveInterval

    OnboardingPage(
      title: Text("Keep tabs \(Text("tidy").foregroundStyle(RGBA(accent.ink).color))."),
      subtitle: nil,
      isLive: isLive
    ) {
      VStack(spacing: Spacing.medium) {
        DeckPreview(isGrid: isGrid, look: model.spaceLook, dark: colorScheme == .dark, accent: RGBA(accent.fill).color)
          .frame(maxHeight: .infinity)
          .animation(reduceMotion ? nil : Motion.layout.animation, value: isGrid)
        OnboardingCard {
          VStack(spacing: Spacing.small) {
            HStack(spacing: Spacing.tight) {
              choicePill(title: "Stack", systemImage: "square.stack.fill", selected: !isGrid) {
                controller.settings.setDeckGrid(false)
              }
              choicePill(title: "Grid", systemImage: "square.grid.2x2.fill", selected: isGrid) {
                controller.settings.setDeckGrid(true)
              }
            }
            .padding(.horizontal, Spacing.small)
            OnboardingDivider()
            VStack(alignment: .leading, spacing: Spacing.tight) {
              Text("Auto-archive inactive tabs")
                .textRole(.tiny)
                .foregroundStyle(SemanticColor.supporting.scheme.style)
                .padding(.horizontal, Spacing.small)
              HStack(spacing: Spacing.hairline) {
                ForEach(Self.intervals, id: \.interval) { item in
                  let selected = interval == item.interval
                  Button {
                    controller.settings.setArchiveInterval(item.interval)
                  } label: {
                    Text(item.label)
                      .textRole(.tiny)
                      .fontWeight(selected ? .semibold : .regular)
                      .foregroundStyle(selected ? RGBA(accent.onFill).color : SemanticColor.text.color)
                      .frame(maxWidth: .infinity, minHeight: 34)
                      .background(selected ? RGBA(accent.fill).color : SemanticColor.rest.color.opacity(0.6), in: .capsule)
                      .contentShape(.capsule)
                  }
                  .buttonStyle(.ardiaFilled)
                  .accessibilityAddTraits(selected ? .isSelected : [])
                }
              }
              .padding(.horizontal, Spacing.small)
            }
          }
          .padding(.vertical, Spacing.small)
        }
      }
    } actions: {
      OnboardingPrimaryButton(title: "Continue", action: controller.advance)
    }
  }

  private func choicePill(title: String, systemImage: String, selected: Bool, action: @escaping () -> Void) -> some View {
    Button(action: action) {
      Label(title, systemImage: systemImage)
        .textRole(.supporting)
        .fontWeight(selected ? .semibold : .regular)
        .foregroundStyle(selected ? RGBA(accent.onFill).color : SemanticColor.text.color)
        .frame(maxWidth: .infinity, minHeight: 40)
        .background(selected ? RGBA(accent.fill).color : SemanticColor.rest.color.opacity(0.6), in: .capsule)
        .contentShape(.capsule)
    }
    .buttonStyle(.ardiaFilled)
    .accessibilityAddTraits(selected ? .isSelected : [])
  }
}

private struct DeckPreview: View {
  let isGrid: Bool
  let look: SpaceLook
  let dark: Bool
  let accent: Color

  @Environment(\.glassClarity) private var clarity

  var body: some View {
    ZStack(alignment: .bottom) {
      SpaceGradient(look: look, incognito: false, dark: dark)
      Group {
        if isGrid {
          LazyVGrid(columns: [GridItem(.flexible(), spacing: Spacing.small), GridItem(.flexible(), spacing: Spacing.small)], spacing: Spacing.small) {
            miniTabCard(title: "Ardia", url: "https://ardia.dev", highlighted: true)
              .frame(minHeight: 148)
            miniTabCard(title: "GitHub", url: "https://github.com", highlighted: false)
              .frame(minHeight: 148)
            miniTabCard(title: "Linear", url: "https://linear.app", highlighted: false)
              .frame(minHeight: 148)
            miniTabCard(title: "Notion", url: "https://notion.so", highlighted: false)
              .frame(minHeight: 148)
          }
          .padding(Spacing.page)
          .padding(.bottom, 52)
        } else {
          ZStack {
            miniTabCard(title: "Linear", url: "https://linear.app", highlighted: false)
              .frame(width: 170, height: 268)
              .offset(x: -58, y: 14)
              .rotationEffect(.degrees(-6))
              .opacity(0.75)
            miniTabCard(title: "GitHub", url: "https://github.com", highlighted: false)
              .frame(width: 170, height: 268)
              .offset(x: 58, y: 14)
              .rotationEffect(.degrees(6))
              .opacity(0.75)
            miniTabCard(title: "Ardia", url: "https://ardia.dev", highlighted: true)
              .frame(width: 186, height: 294)
          }
          .padding(.bottom, 50)
        }
      }
      .frame(maxWidth: .infinity, maxHeight: .infinity)

      Image(systemName: "plus")
        .textRole(.supporting)
        .fontWeight(.medium)
        .foregroundStyle(SemanticColor.text.scheme.style)
        .frame(width: 38, height: 38)
        .clarityGlass(
          GlassTokens.glass(clarity: clarity, interactive: false, tint: SpaceInk.glassTint(for: look, incognito: false), incognito: false),
          clarity: clarity,
          in: .circle
        )
        .padding(.bottom, Spacing.small)
    }
    .frame(maxWidth: .infinity, minHeight: 200, maxHeight: .infinity)
    .clipShape(.rect(cornerRadius: Radius.sheet, style: .continuous))
    .overlay {
      RoundedRectangle(cornerRadius: Radius.sheet, style: .continuous)
        .strokeBorder(.separator, lineWidth: 1)
    }
    .shadow(color: OnboardingInk.cardShadow.color, radius: 14, y: 6)
    .accessibilityHidden(true)
  }

  private func miniTabCard(title: String, url: String, highlighted: Bool) -> some View {
    let page = dark ? ColorRoles.previewDarkPage.color : Color.white
    let ink = dark ? Color.white : Color.black
    return VStack(alignment: .leading, spacing: Spacing.tight) {
      HStack(spacing: Spacing.hairline) {
        Favicon(image: nil, pageURL: url, size: 14)
        Text(verbatim: title)
          .textRole(.tiny)
          .fontWeight(.semibold)
          .foregroundStyle(ink)
          .lineLimit(1)
        Spacer(minLength: 0)
      }
      Capsule().fill(ink.opacity(0.18)).frame(height: 6)
      Capsule().fill(ink.opacity(0.11)).frame(maxWidth: 96).frame(height: 6)
      RoundedRectangle(cornerRadius: Radius.control, style: .continuous)
        .fill(highlighted ? accent.opacity(dark ? 0.24 : 0.14) : ink.opacity(0.06))
        .frame(maxWidth: .infinity, maxHeight: .infinity)
      Capsule().fill(ink.opacity(0.14)).frame(maxWidth: 110).frame(height: 5)
    }
    .padding(Spacing.small)
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    .background(page, in: .rect(cornerRadius: Radius.card, style: .continuous))
    .overlay {
      RoundedRectangle(cornerRadius: Radius.card, style: .continuous)
        .strokeBorder(highlighted ? accent.opacity(0.85) : ink.opacity(0.1), lineWidth: highlighted ? 2 : 1)
    }
    .shadow(color: OnboardingInk.cardShadow.color, radius: 8, y: 3)
  }
}
