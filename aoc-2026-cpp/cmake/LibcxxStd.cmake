# Build libc++'s installed std module once, using the same flags as the solutions.
execute_process(
    COMMAND "${CMAKE_CXX_COMPILER}" -stdlib=libc++ -print-library-module-manifest-path
    OUTPUT_VARIABLE manifest_path
    OUTPUT_STRIP_TRAILING_WHITESPACE
    COMMAND_ERROR_IS_FATAL ANY)
file(READ "${manifest_path}" manifest)
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${manifest_path}")
cmake_path(GET manifest_path PARENT_PATH manifest_dir)
string(JSON module_count LENGTH "${manifest}" modules)
math(EXPR last_module "${module_count} - 1")
foreach(index RANGE 0 ${last_module})
    string(JSON module_name GET "${manifest}" modules ${index} logical-name)
    if(module_name STREQUAL "std")
        string(JSON std_source GET "${manifest}" modules ${index} source-path)
        cmake_path(ABSOLUTE_PATH std_source BASE_DIRECTORY "${manifest_dir}" NORMALIZE)
        break()
    endif()
endforeach()
if(NOT EXISTS "${std_source}")
    message(FATAL_ERROR "The libc++ module manifest at ${manifest_path} must provide std.cppm.")
endif()

cmake_path(GET std_source PARENT_PATH std_source_dir)
add_library(libcxx_std STATIC)
target_sources(libcxx_std PUBLIC FILE_SET CXX_MODULES
    BASE_DIRS "${std_source_dir}" FILES "${std_source}")
target_compile_options(libcxx_std PRIVATE -Wno-reserved-module-identifier)
