DEFINES += MODEL_OUTPUT_DIR
DEFINES += MODEL_LIB_NAME
DEFINES += MODEL_LIB_PATH

MODEL_OUTPUT_DIR = $$PWD/../../~Eval
MODEL_LIB_NAME = HYPlotGraph
if(!debug_nd_release|build_pass):CONFIG(debug, debug|release) {
    MODEL_LIB_PATH = $$MODEL_OUTPUT_DIR/Debug
} else {
    MODEL_LIB_PATH = $$MODEL_OUTPUT_DIR/Release
}

if(!debug_and_release|build_pass):CONFIG(debug, debug|release) {
    MODEL_LIB_NAME = $$MODEL_LIB_NAME"d"
} else {
}


unix|win32-g++ {
    LIBS += -L$$MODEL_LIB_PATH
    LIBS += -l$$MODEL_LIB_NAME
} else {
    LIBS += $$MODEL_LIB_PATH/$$MODEL_LIB_NAME".lib"
}

INCLUDEPATH += $$PWD/
