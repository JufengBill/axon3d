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
    auto* viewMode = new QComboBox;
    viewMode->addItem(QStringLiteral("Free orbit"), Axon3DWidget::FreeOrbit);
    viewMode->addItem(QStringLiteral("Face wall"), Axon3DWidget::FaceWall);

    auto* coord = new QComboBox;
    coord->addItem(QStringLiteral("Box"), Axon3DWidget::Box);
    coord->addItem(QStringLiteral("Frame"), Axon3DWidget::Frame);
    coord->addItem(QStringLiteral("None"), Axon3DWidget::CoordNone);

    auto* style = new QComboBox;
    style->addItem(QStringLiteral("Filled"), Axon3DWidget::Filled);
    style->addItem(QStringLiteral("Filled+Mesh"), Axon3DWidget::FilledMesh);
    style->addItem(QStringLiteral("Wireframe"), Axon3DWidget::Wireframe);
    style->addItem(QStringLiteral("Points"), Axon3DWidget::Points);

    auto* legend = new QCheckBox(QStringLiteral("Legend"));
    legend->setChecked(true);
    auto* legendPlace = new QComboBox;
    legendPlace->addItem(QStringLiteral("Auto"), Axon3DWidget::LegendAuto);
    legendPlace->addItem(QStringLiteral("Left (screen)"), Axon3DWidget::LegendLeft);
    legendPlace->addItem(QStringLiteral("Right (screen)"), Axon3DWidget::LegendRight);
    legendPlace->addItem(QStringLiteral("Axis wall"), Axon3DWidget::LegendAxisAttached);
    auto* ortho = new QCheckBox(QStringLiteral("Ortho"));
    ortho->setChecked(true);
    auto* darkBg = new QCheckBox(QStringLiteral("Dark background"));
    darkBg->setChecked(true);
    auto* logZ = new QCheckBox(QStringLiteral("Log Z colormap"));
    auto* hud = new QCheckBox(QStringLiteral("Perf HUD"));
    hud->setChecked(false);

    auto* stride = new QPushButton(QStringLiteral("Toggle stride 1/4"));
    auto* overlay = new QPushButton(QStringLiteral("Add mid polyline"));
    auto* save = new QPushButton(QStringLiteral("Save PNG"));
    auto* hint = new QLabel(QStringLiteral(
        "Property-driven demo\n"
        "Drag: rotate / face-wall\n"
        "Wheel: zoom"));

    side->addWidget(new QLabel(QStringLiteral("viewMode")));
    side->addWidget(viewMode);
    side->addWidget(new QLabel(QStringLiteral("coordStyle")));
    side->addWidget(coord);
    side->addWidget(new QLabel(QStringLiteral("plotStyle")));
    side->addWidget(style);
    side->addWidget(legend);
    side->addWidget(new QLabel(QStringLiteral("legendLayout")));
    side->addWidget(legendPlace);
    side->addWidget(ortho);
    side->addWidget(darkBg);
    side->addWidget(logZ);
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
    plot->setPlotStyle(Axon3DWidget::Filled);
    plot->setCoordStyle(Axon3DWidget::Box);
    plot->setLegendVisible(true);

    bool bigStride = false;
    QObject::connect(viewMode, QOverload<int>::of(&QComboBox::currentIndexChanged), plot,
                     [plot, viewMode](int) {
                         plot->setViewMode(static_cast<Axon3DWidget::ViewMode>(
                             viewMode->currentData().toInt()));
                     });
    QObject::connect(coord, QOverload<int>::of(&QComboBox::currentIndexChanged), plot,
                     [plot, coord](int) {
                         plot->setCoordStyle(coord->currentData().toInt());
                     });
    QObject::connect(style, QOverload<int>::of(&QComboBox::currentIndexChanged), plot,
                     [plot, style](int) {
                         plot->setPlotStyle(style->currentData().toInt());
                     });
    QObject::connect(legend, &QCheckBox::toggled, plot, &Axon3DWidget::setLegendVisible);
    QObject::connect(legendPlace, QOverload<int>::of(&QComboBox::currentIndexChanged), plot,
                     [plot, legendPlace](int) {
                         plot->setLegendLayout(legendPlace->currentData().toInt());
                     });
    QObject::connect(ortho, &QCheckBox::toggled, plot, &Axon3DWidget::setOrtho);
    QObject::connect(darkBg, &QCheckBox::toggled, plot, [plot](bool on) {
        plot->setBackgroundColor(on ? QColor::fromRgbF(0.12, 0.12, 0.14)
                                    : QColor::fromRgbF(0.92, 0.92, 0.94));
    });
    QObject::connect(logZ, &QCheckBox::toggled, plot, [plot](bool on) {
        plot->setAxisLog(2, on);
    });
    QObject::connect(hud, &QCheckBox::toggled, plot, &Axon3DWidget::setPerfHudVisible);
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
