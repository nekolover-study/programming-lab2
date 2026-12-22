#pragma once
#include "../Task6/hash.hpp"
#include "../common/array.hpp"
#include <fstream>
#include <sstream>
#include <iostream>
#include <string>
#include <stdexcept>

namespace task2 {
using namespace std;

class Set {
  Chain h;

public:
  void add(const string &k) { h.put(k, 1); }
  bool has(const string &k) const { return h.get(k).has_value(); }
  void del(const string &k) { h.del(k); }
  auto keys() const { return h.keys(); }
};

inline void fileSet(string path, string query) {
  Set s;
  ifstream file(path);
  string k, op, extra;
  while (file >> k)
    s.add(k);
  file.close();
  istringstream in(query);
  if (!(in >> op >> k) || in >> extra)
    throw invalid_argument("operation key");
  if (op == "SET_AT") {
    cout << (s.has(k) ? "TRUE" : "FALSE");
    return;
  }
  if (op == "SETADD")
    s.add(k);
  else if (op == "SETDEL")
    s.del(k);
  else
    throw invalid_argument("operation");
  ofstream out(path);
  auto keys = s.keys();
  Array<string> a;
  for (auto &key : keys)
    a.push(key);
  for (size_t i = 0; i < a.size(); i++)
    out << a.at(i) << '\n';
  if (!out)
    throw runtime_error("write");
  cout << "OK";
}
} // namespace task2
