#pragma once
#include "../common/stack.hpp"
#include <iostream>
#include <string>
#include <stdexcept>

namespace task1 {
using namespace std;

inline void brackets() {
  string s;
  getline(cin, s);
  Stack<size_t> open;
  for (size_t i = 0; i < s.size(); ++i)
    if (s[i] == '(')
      open.push(i);
    else if (s[i] == ')') {
      if (open.size())
        open.pop();
      else
        s[i] = 0;
    }
  while (open.size())
    s[open.pop()] = 0;
  for (char c : s)
    if (c)
      cout << c;
}
} // namespace task1
