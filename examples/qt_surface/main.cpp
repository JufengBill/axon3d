#include <QApplication>
#include <QCheckBox>
#include <QComboBox>
#include <QHBoxLayout>
#include <QLabel>
#include <QMainWindow>
#include <QPushButton>
#include <QSurfaceFormat>
#include <QVBoxLayout>
#include <QWidget>
#include <cmath>
#include <vector>

#include "Axon3DWidget.h"

static std::vector<double> makeSinc(unsigned n)
{
    std::vector<double> z(n * n);
    for (unsigned r = 0; r < n; ++r) {
        for (unsigned c = 0; c < n; ++c) {
            const double x = -8.0 + 16.0 * c / (n - 1);
            const double y = -8.0 + 16.0 * r / (n - 1);
            const double rad = std::sqrt(x * x + y * y) + 1e-9;
            z[r * n + c] = std::sin(rad) / rad;
        }
    }
    return z;
}

int main(int argc, char** argv)
{
    QApplication app(argc, argv);
    QSurfaceFormat fmt;
    fmt.setDepthBufferSize(24);
    fmt.setVersion(3, 3);
    fmt.setProfile(QSurfaceFormat::CoreProfile);
    QSurfaceFormat::setDefaultFormat(fmt);

    QMainWindow win;
    auto* central = new QWidget;
    auto* layout = new QHBoxLayout(central);
    auto* plot = new Axon3DWidget;
    layout->addWidget(plot, 1);

    auto* side = new QVBoxLayout;
    auto* faceWall = new QCheckBox(QStringLiteral("Face wall"));
    auto* logZ = new QCheckBox(QStringLiteral("Log Z colormap"));
    auto* legend = new QCheckBox(QStringLiteral("Legend"));
    legend->setChecked(true);
    auto* hud = new QCheckBox(QStringLiteral("Perf HUD"));
    hud->setChecked(true);
    auto* style = new QComboBox;
    style->addItem(QStringLiteral("Filled"), 1);
    style->addItem(QStringLiteral("Filled+Mesh"), 2);
    style->addItem(QStringLiteral("Wireframe"), 3);
    style->addItem(QStringLiteral("Points"), 4);
    style->addItem(QStringLiteral("None"), 0);
    auto* stride = new QPushButton(QStringLiteral("Toggle stride 1/4"));
    auto* overlay = new QPushButton(QStringLiteral("Add mid polyline"));
    auto* save = new QPushButton(QStringLiteral("Save PNG"));
    auto* hint = new QLabel(QStringLiteral(
        "Public Axon3D demo\nDrag: rotate / face-wall\nWheel: zoom"));
    side->addWidget(new QLabel(QStringLiteral("Plot style")));
    side->addWidget(style);
    side->addWidget(faceWall);
    side->addWidget(logZ);
    side->addWidget(legend);
    side->addWidget(hud);
    side->addWidget(stride);
    side->addWidget(overlay);
    side->addWidget(save);
    side->addWidget(hint);
    side->addStretch(1);
    layout->addLayout(side);
    win.setCentralWidget(central);
    win.resize(960, 640);
    win.setWindowTitle(QStringLiteral("Axon3D qt_surface"));

    const unsigned n = 96;
    const auto z = makeSinc(n);
    plot->loadGrid(z.data(), n, n, -8.0, 8.0, -8.0, 8.0);
    plot->setAxisTitles(QStringLiteral("Y"), QStringLiteral("X"), QStringLiteral("Z"));
    plot->setPlotStyle(1);

    bool bigStride = false;
    QObject::connect(faceWall, &QCheckBox::toggled, plot, &Axon3DWidget::setFaceWall);
    QObject::connect(logZ, &QCheckBox::toggled, plot, [plot](bool on) {
        plot->setAxisLog(2, on);
    });
    QObject::connect(legend, &QCheckBox::toggled, plot, &Axon3DWidget::setLegendVisible);
    QObject::connect(hud, &QCheckBox::toggled, plot, &Axon3DWidget::setPerfHudVisible);
    QObject::connect(style, QOverload<int>::of(&QComboBox::currentIndexChanged), plot,
                     [plot, style](int) {
                         plot->setPlotStyle(style->currentData().toInt());
                     });
    QObject::connect(stride, &QPushButton::clicked, plot, [plot, &bigStride]() {
        bigStride = !bigStride;
        plot->setMeshStride(bigStride ? 4u : 1u);
    });
    QObject::connect(overlay, &QPushButton::clicked, plot, [plot, n, &z]() {
        plot->clearOverlays();
        std::vector<double> xyz;
        const unsigned r = n / 2;
        for (unsigned c = 0; c < n; ++c) {
            const double x = -8.0 + 16.0 * c / (n - 1);
            xyz.push_back(x);
            xyz.push_back(0.0);
            xyz.push_back(z[r * n + c]);
        }
        plot->addOverlayPolyline(xyz.data(), n, 1.f, 1.f, 0.f, 1.f, 2.f);
    });
    QObject::connect(save, &QPushButton::clicked, plot, [plot]() {
        plot->savePng(QStringLiteral("axon3d_qt_surface.png"));
    });

    win.show();
    return app.exec();
}
