#pragma once
namespace base {
template <typename Signature>
class OnceCallback;
using OnceClosure = OnceCallback<void()>;
}
