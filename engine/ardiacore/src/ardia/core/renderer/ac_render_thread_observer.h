#ifndef ARDIA_CORE_RENDERER_AC_RENDER_THREAD_OBSERVER_H_
#define ARDIA_CORE_RENDERER_AC_RENDER_THREAD_OBSERVER_H_

#include <string>
#include <string_view>
#include <utility>

#include "ardia/core/mojom/ardiacore.mojom.h"
#include "base/functional/bind.h"
#include "base/memory/discardable_memory_allocator.h"
#include "base/no_destructor.h"
#include "content/public/renderer/render_thread_observer.h"
#include "mojo/public/cpp/bindings/associated_receiver_set.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_registry.h"
#include "third_party/blink/public/web/web_script_source.h"
#include "url/gurl.h"

namespace ardiacore {

class ACRenderThreadObserver : public content::RenderThreadObserver,
                               public mojom::ACRendererConfig {
 public:
  void RegisterMojoInterfaces(
      blink::AssociatedInterfaceRegistry* associated_interfaces) override {
    associated_interfaces->AddInterface<mojom::ACRendererConfig>(
        base::BindRepeating(&ACRenderThreadObserver::Bind,
                            base::Unretained(this)));
  }
  void UnregisterMojoInterfaces(
      blink::AssociatedInterfaceRegistry* associated_interfaces) override {
    associated_interfaces->RemoveInterface(mojom::ACRendererConfig::Name_);
  }

  static const blink::WebScriptSource& PageScript() {
    return Sources().page;
  }

  static const blink::WebScriptSource& SubframeScript() {
    return Sources().subframe;
  }

  static const blink::WebString& DeferredFeatures() {
    return Sources().features;
  }

  void SetPageScript(const std::string& script) override {
    auto& sources = Sources();
    sources.page.code = blink::WebString::FromUtf8(script);
    sources.subframe.code = blink::WebString();
    sources.features = blink::WebString();
    const std::string_view source(script);
    constexpr std::string_view separator = ",\n";
    constexpr std::string_view closing = "\n})";
    const size_t begin = source.find("(function preparePage(post, load, install)");
    const size_t split = source.find(",\n(function installPageFeatures(env)", begin);
    const size_t end = source.find("\n}))", split);
    if (end == std::string_view::npos) {
      return;
    }
    const size_t features = split + separator.size();
    sources.subframe.code =
        blink::WebString::FromUtf8(source.substr(begin, split - begin));
    sources.features = blink::WebString::FromUtf8(
        source.substr(features, end + closing.size() - features));
  }

  void ReleaseFreeDiscardableMemory() override {
    if (base::DiscardableMemoryAllocator::HasInstance()) {
      base::DiscardableMemoryAllocator::GetInstance()->ReleaseFreeMemory();
    }
  }

 private:
  struct PageSources {
    blink::WebScriptSource page{blink::WebString(),
                                blink::WebURL(GURL("ardia://page-script"))};
    blink::WebScriptSource subframe{blink::WebString(),
                                    blink::WebURL(GURL("ardia://subframe"))};
    blink::WebString features;
  };

  static PageSources& Sources() {
    static base::NoDestructor<PageSources> sources;
    return *sources;
  }

  void Bind(mojo::PendingAssociatedReceiver<mojom::ACRendererConfig> receiver) {
    receivers_.Add(this, std::move(receiver));
  }

  mojo::AssociatedReceiverSet<mojom::ACRendererConfig> receivers_;
};

}

#endif
