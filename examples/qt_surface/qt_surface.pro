QT += core gui widgets
greaterThan(QT_MAJOR_VERSION, 5): QT += openglwidgets
else: QT += opengl

CONFIG += c++17
TARGET = qt_surface
TEMPLATE = app

SOURCES += main.cpp

include($$PWD/../../bindings/qt/axon3d_qt.pri)

# Build Rust cdylib first, e.g.:
#   cargo build -p axon3d-ffi --release
