cmake_minimum_required(VERSION 3.31)

project(MiniUCI LANGUAGES CXX)

include(FetchContent)

FetchContent_Declare(
    raylib
    GIT_REPOSITORY https://github.com/raysan5/raylib
    GIT_TAG 02566453880e06bec97f5b8160fa6fe1e98397ca # 6.2
)

# TODO: It would be cool to avoid downloading and compiling Raylib if it is already available on the
# host system. I do not want to figure that out right now, but maybe later.
FetchContent_MakeAvailable(raylib)

set(CMAKE_CXX_STANDARD 26)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_CXX_SCAN_FOR_MODULES OFF)

add_executable(miniuci src/board.cpp src/main.cpp)

target_link_libraries(miniuci PRIVATE raylib)
