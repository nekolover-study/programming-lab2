#pragma once
#include "../Task2/set.hpp"
#include <sstream>
#include <iostream>
#include <string>
#include <stdexcept>

namespace task3 {
using namespace std;

using task2::Set;

inline void print(const vector<string> &a) {
  for (size_t i = 0; i < a.size(); ++i)
    cout << (i ? " " : "") << a[i];
}
inline void best() {
  Array<Set> sets;
  string row;
  while (getline(cin, row)) {
    Set s;
    istringstream in(row);
    unsigned long long x;
    while (in >> x)
      s.add(to_string(x));
    sets.push(std::move(s));
  }
  vector<string> ans;
  size_t l = 0, r = 1;
  for (size_t i = 0; i < sets.size(); ++i) {
    auto keys = sets.at(i).keys();
    for (size_t j = i + 1; j < sets.size(); ++j) {
      vector<string> common;
      for (auto &x : keys)
        if (sets.at(j).has(x))
          common.push_back(x);
      if (common.size() >= ans.size()) {
        ans = common;
        l = i;
        r = j;
      }
    }
  }
  print(sets.at(l).keys());
  cout << " | ";
  print(sets.at(r).keys());
  cout << " => ";
  print(ans);
  cout << " (" << ans.size() << ")";
}
} // namespace task3
