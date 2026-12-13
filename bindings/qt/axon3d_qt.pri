# Include from a Qt .pro that links axon3d.dll / libaxon3d.so
INCLUDEPATH += $$PWD/../cpp
INCLUDEPATH += $$PWD

HEADERS += $$PWD/Axon3DWidget.h
SOURCES += $$PWD/Axon3DWidget.cpp

# cdylib is named axon3d.dll / libaxon3d.so (see axon3d-ffi Cargo.toml [lib] name)
win32 {
    CONFIG(debug, debug|release) {
        LIBS += -L$$PWD/../../target/debug -laxon3d
    } else {
        LIBS += -L$$PWD/../../target/release -laxon3d
    }
} else {
    CONFIG(debug, debug|release) {
        LIBS += -L$$PWD/../../target/debug -laxon3d
    } else {
        LIBS += -L$$PWD/../../target/release -laxon3d
    }
}

QT += widgets
# Qt5: QOpenGLWidget lives in widgets + opengl; Qt6: openglwidgets module
greaterThan(QT_MAJOR_VERSION, 5) {
    QT += openglwidgets
} else {
    QT += opengl
}
