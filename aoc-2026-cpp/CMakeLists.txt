cmake_minimum_required(VERSION 3.28)
project(aoc2026 LANGUAGES CXX)

if(NOT CMAKE_CXX_COMPILER_ID STREQUAL "Clang" OR
   NOT CMAKE_CXX_COMPILER_VERSION MATCHES "^23\\.")
    message(FATAL_ERROR "Configure with clang++-23 using 'cmake --preset clang23'.")
endif()

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

add_compile_options(-stdlib=libc++)
add_link_options(-stdlib=libc++)
include(cmake/LibcxxStd.cmake)

if(NOT CMAKE_CURRENT_SOURCE_DIR STREQUAL CMAKE_CURRENT_BINARY_DIR)
    file(CREATE_LINK "${CMAKE_CURRENT_BINARY_DIR}/compile_commands.json"
                     "${CMAKE_CURRENT_SOURCE_DIR}/compile_commands.json" SYMBOLIC)
endif()

include(CTest)

foreach(day IN ITEMS day01 day02 day03 day04 day05 day06
                     day07 day08 day09 day10 day11 day12)
    set(day_dir "${CMAKE_CURRENT_SOURCE_DIR}/${day}")
    foreach(filename IN ITEMS input.txt test.txt)
        if(NOT EXISTS "${day_dir}/${filename}")
            file(TOUCH "${day_dir}/${filename}")
        endif()
    endforeach()

    foreach(part IN ITEMS part1 part2)
        set(target "${day}_${part}")
        add_executable(${target} main.cpp)
        target_link_libraries(${target} PRIVATE libcxx_std)
        target_compile_definitions(${target} PRIVATE
            AOC_DAY_DIR="${day_dir}"
            AOC_SOLUTION_MODULE=aoc.${day}.${part})
        target_sources(${target} PRIVATE
            FILE_SET CXX_MODULES FILES "${day}/${part}.cppm")

        if(BUILD_TESTING)
            add_test(NAME ${target} COMMAND ${target} --test)
            set_tests_properties(${target} PROPERTIES SKIP_RETURN_CODE 77)
        endif()
    endforeach()
endforeach()
