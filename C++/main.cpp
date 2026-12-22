#include "Task1/brackets.hpp"
#include "Task2/set.hpp"
#include "Task3/intersection.hpp"
#include "Task4/pyramid.hpp"
#include "Task5/view.hpp"
#include "Task6/benchmark.hpp"
#include "Task7/lfu.hpp"

using namespace std;
int main(int argc, char **argv) try {
  string mode = argc > 1 ? argv[1] : "";
  if (argc == 5 && mode == "--file" && string(argv[3]) == "--query")
    task2::fileSet(argv[2], argv[4]);
  else if (mode == "brackets")
    task1::brackets();
  else if (mode == "sets")
    task3::best();
  else if (mode == "pyramid")
    task4::pyramid();
  else if (mode == "view")
    task5::view();
  else if (mode == "fold")
    task6::folding();
  else if (mode == "hash")
    task6::compare();
  else if (mode == "lfu")
    task7::run();
  else
    throw invalid_argument("brackets sets pyramid view hash fold lfu");
  cout << endl;
} catch (const exception &e) {
  cerr << e.what() << endl;
  return 1;
}
