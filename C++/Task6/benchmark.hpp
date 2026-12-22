#pragma once
#include "hash.hpp"
#include "../common/array.hpp"
#include <chrono>
#include <iostream>
#include <string>
#include <stdexcept>

namespace task6 {
using namespace std;

using Clock = chrono::steady_clock;
template <class H> void bench(string label, Array<string> &keys) {
  H h;
  auto t = Clock::now();
  auto lap = [&]() {
    auto now = Clock::now();
    auto v = chrono::duration_cast<chrono::microseconds>(now - t).count();
    t = now;
    return v;
  };
  for (size_t i = 0; i < keys.size(); ++i)
    h.put(keys.at(i), i);
  auto a = lap();
  for (size_t i = 0; i < keys.size(); ++i)
    if (h.get(keys.at(i)) != static_cast<long long>(i))
      throw logic_error("lost key");
  auto b = lap();
  for (size_t i = 0; i < keys.size(); ++i)
    if (!h.del(keys.at(i)))
      throw logic_error("erase");
  auto c = lap();
  cout << label << " " << keys.size() << " " << a << " " << b << " " << c
       << " us";
}

inline void compare() {
  int n = 0;
  cin >> n;
  Array<string> a;
  for (int i = 0; i < n; ++i)
    a.push("k" + to_string(i * 7919LL));
  bench<Chain>("Chain", a);
  cout << '\n';
  bench<Cuckoo>("Cuckoo", a);
}

inline void folding() {
  string k;
  cin >> k;
  Chain h;
  Array<string> a;
  a.push(k);
  h.put(a.at(0), fold(k));
  cout << fold(k) << " slot=" << fold(k) % 16
       << " value=" << h.get(k).value();
}
} // namespace task6
