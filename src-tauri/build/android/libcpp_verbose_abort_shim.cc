#include <cstdlib>
#include <cstdarg>

namespace std {
inline namespace __ndk1 {
void __libcpp_verbose_abort(const char*, ...) {
  std::abort();
}
}
}
