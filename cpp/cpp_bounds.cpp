#include <cstddef>
#include <iostream>

int main()
{
    int values[]{10, 20, 30};
    std::size_t index{};

    std::cout << "Enter an index (0-2): ";

    if (!(std::cin >> index))
    {
        std::cerr << "Invalid input\n";
        return 1;
    }

    std::cout << "Value: " << values[index] << '\n';

    return 0;
}
