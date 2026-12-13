#include "Axon3DWidget.h"

#include <QElapsedTimer>
#include <QMouseEvent>
#include <QPainter>
#include <QOpenGLContext>
#include <QWheelEvent>
#include <cmath>

#include "../cpp/axon3d.h"

Axon3DWidget::Axon3DWidget(QWidget* parent)
    : QOpenGLWidget(parent)
{
    m_handle = axon3d_create();
    setMouseTracking(true);
    setFocusPolicy(Qt::StrongFocus);
}

Axon3DWidget::~Axon3DWidget()
{
    makeCurrent();
    axon3d_destroy(m_handle);
    m_handle = nullptr;
    doneCurrent();
}

void* Axon3DWidget::resolveProc(const char* name)
{
    QOpenGLContext* ctx = QOpenGLContext::currentContext();
    if (!ctx) {
        return nullptr;
    }
    return reinterpret_cast<void*>(ctx->getProcAddress(QByteArray(name)));
}

void Axon3DWidget::initializeGL()
{
    initializeOpenGLFunctions();
    if (m_handle) {
        m_glReady = (axon3d_gl_init(m_handle, &Axon3DWidget::resolveProc) == 0);
        axon3d_set_rotation(m_handle, m_xRot, m_yRot, m_zRot);
        axon3d_set_zoom(m_handle, m_zoom);
        axon3d_set_face_wall(m_handle, m_faceWall ? 1 : 0);
        axon3d_set_wall_view(m_handle, m_wallSkew, m_wallOpen, m_wallHeight);
    }
}

void Axon3DWidget::resizeGL(int w, int h)
{
    if (m_handle) {
        axon3d_resize(m_handle, w, h, static_cast<float>(devicePixelRatioF()));
    }
}

void Axon3DWidget::paintGL()
{
    if (!(m_handle && m_glReady)) {
        return;
    }
    // Sample dirty before paint clears it (view-only frames should skip rebuild).
    m_lastRebuild = axon3d_mesh_needs_rebuild(m_handle) != 0;
    QElapsedTimer timer;
    timer.start();
    axon3d_paint(m_handle);
    m_lastPaintMs = timer.nsecsElapsed() / 1e6;
    constexpr double kAlpha = 0.15;
    m_avgPaintMs = (m_paintCount == 0)
        ? m_lastPaintMs
        : (m_avgPaintMs * (1.0 - kAlpha) + m_lastPaintMs * kAlpha);
    ++m_paintCount;
}

void Axon3DWidget::paintEvent(QPaintEvent* e)
{
    QOpenGLWidget::paintEvent(e);
    QPainter p(this);
    p.setRenderHint(QPainter::TextAntialiasing, true);
    if (m_hudVisible) {
        drawPerfHud(p);
    }
    if (m_titleLeft.isEmpty() && m_titleBottom.isEmpty() && m_titleRight.isEmpty()) {
        return;
    }
    p.setPen(QColor(230, 230, 230));
    QFont f = font();
    f.setPointSize(10);
    p.setFont(f);
    if (!m_titleLeft.isEmpty()) {
        p.save();
        p.translate(18, height() / 2);
        p.rotate(-90);
        p.drawText(QRect(-120, -20, 240, 40), Qt::AlignCenter, m_titleLeft);
        p.restore();
    }
    if (!m_titleBottom.isEmpty()) {
        p.drawText(QRect(0, height() - 28, width(), 24), Qt::AlignCenter, m_titleBottom);
    }
    if (!m_titleRight.isEmpty()) {
        p.save();
        p.translate(width() - 18, height() / 2);
        p.rotate(90);
        p.drawText(QRect(-120, -20, 240, 40), Qt::AlignCenter, m_titleRight);
        p.restore();
    }
}

void Axon3DWidget::drawPerfHud(QPainter& p)
{
    uint32_t cols = 0, rows = 0, stride = 0, verts = 0, tris = 0;
    if (m_handle) {
        axon3d_mesh_stats(m_handle, &cols, &rows, &stride, &verts, &tris);
    }
    const double fps = (m_avgPaintMs > 1e-6) ? (1000.0 / m_avgPaintMs) : 0.0;
    const QString text = QStringLiteral(
        "Axon3D HUD\n"
        "paint: %1 ms  (avg %2 ms)\n"
        "≈ %3 FPS\n"
        "rebuild this frame: %4\n"
        "grid: %5 x %6  stride %7\n"
        "verts %8  tris %9\n"
        "tip: drag should keep rebuild=no")
        .arg(m_lastPaintMs, 0, 'f', 2)
        .arg(m_avgPaintMs, 0, 'f', 2)
        .arg(fps, 0, 'f', 0)
        .arg(m_lastRebuild ? QStringLiteral("YES") : QStringLiteral("no"))
        .arg(cols)
        .arg(rows)
        .arg(stride)
        .arg(verts)
        .arg(tris);

    QFont f = font();
    f.setFamily(QStringLiteral("Consolas"));
    f.setPointSize(10);
    p.setFont(f);
    const QFontMetrics fm(f);
    const QRect br = fm.boundingRect(QRect(0, 0, 360, 200), Qt::AlignLeft | Qt::TextWordWrap, text);
    const QRect box(8, 8, br.width() + 16, br.height() + 12);
    p.fillRect(box, QColor(0, 0, 0, 160));
    p.setPen(m_lastRebuild ? QColor(255, 180, 80) : QColor(180, 255, 180));
    p.drawText(box.adjusted(8, 6, -8, -6), Qt::AlignLeft | Qt::TextWordWrap, text);
}

void Axon3DWidget::setPerfHudVisible(bool on)
{
    m_hudVisible = on;
    update();
}

bool Axon3DWidget::loadGrid(const double* z, unsigned cols, unsigned rows,
                            double xmin, double xmax, double ymin, double ymax)
{
    if (!m_handle) {
        return false;
    }
    const int rc = axon3d_load_grid_f64(m_handle, z, cols, rows, xmin, xmax, ymin, ymax);
    update();
    return rc == 0;
}

bool Axon3DWidget::loadXyzGrid(const double* x, const double* y, const double* z,
                               unsigned cols, unsigned rows)
{
    if (!m_handle) {
        return false;
    }
    const int rc = axon3d_load_xyz_grid_f64(m_handle, x, y, z, cols, rows);
    update();
    return rc == 0;
}

void Axon3DWidget::setFaceWall(bool on)
{
    m_faceWall = on;
    if (m_handle) {
        axon3d_set_face_wall(m_handle, on ? 1 : 0);
    }
    update();
    emit viewChanged();
}

void Axon3DWidget::setWallView(double skewDeg, double floorOpen, double wallHeight)
{
    m_wallSkew = skewDeg;
    m_wallOpen = floorOpen;
    m_wallHeight = wallHeight;
    if (m_handle) {
        axon3d_set_wall_view(m_handle, skewDeg, floorOpen, wallHeight);
    }
    update();
    emit viewChanged();
}

void Axon3DWidget::setRotation(double x, double y, double z)
{
    m_xRot = x;
    m_yRot = y;
    m_zRot = z;
    if (m_handle) {
        axon3d_set_rotation(m_handle, x, y, z);
    }
    update();
    emit viewChanged();
}

void Axon3DWidget::setZoom(double z)
{
    m_zoom = z;
    if (m_handle) {
        axon3d_set_zoom(m_handle, z);
    }
    update();
    emit viewChanged();
}

void Axon3DWidget::setOrtho(bool on)
{
    if (m_handle) {
        axon3d_set_ortho(m_handle, on ? 1 : 0);
    }
    update();
}

void Axon3DWidget::setViewportShift(double x, double y)
{
    if (m_handle) {
        axon3d_set_viewport_shift(m_handle, x, y);
    }
    update();
}

void Axon3DWidget::setScale(double x, double y, double z)
{
    if (m_handle) {
        axon3d_set_scale(m_handle, x, y, z);
    }
    update();
    emit viewChanged();
}

void Axon3DWidget::setMeshStride(unsigned stride)
{
    if (m_handle) {
        axon3d_set_mesh_stride(m_handle, stride);
    }
    update();
}

void Axon3DWidget::setPlotStyle(int style)
{
    if (m_handle) {
        axon3d_set_plot_style(m_handle, style);
    }
    update();
}

void Axon3DWidget::setFloorStyle(int style)
{
    if (m_handle) {
        axon3d_set_floor_style(m_handle, style);
    }
    update();
}

void Axon3DWidget::setCoordStyle(int style)
{
    if (m_handle) {
        axon3d_set_coord_style(m_handle, style);
    }
    update();
}

void Axon3DWidget::setAxisLog(int axis, bool isLog)
{
    if (m_handle) {
        axon3d_set_axis_log(m_handle, axis, isLog ? 1 : 0);
    }
    update();
}

bool Axon3DWidget::setColormapRgba(const float* rgba, unsigned count)
{
    if (!m_handle || !rgba || count == 0) {
        return false;
    }
    const int rc = axon3d_set_colormap_rgba(m_handle, rgba, count);
    update();
    return rc == 0;
}

void Axon3DWidget::setLegendVisible(bool on)
{
    if (m_handle) {
        axon3d_set_legend_visible(m_handle, on ? 1 : 0);
    }
    update();
}

void Axon3DWidget::setMouseEnabled(bool on)
{
    if (m_handle) {
        axon3d_set_mouse_enabled(m_handle, on ? 1 : 0);
    }
}

bool Axon3DWidget::mouseEnabled() const
{
    return m_handle && axon3d_mouse_enabled(m_handle) != 0;
}

bool Axon3DWidget::meshNeedsRebuild() const
{
    return m_handle && axon3d_mesh_needs_rebuild(m_handle) != 0;
}

void Axon3DWidget::setAxisTitles(const QString& left, const QString& bottom, const QString& right)
{
    m_titleLeft = left;
    m_titleBottom = bottom;
    m_titleRight = right;
    if (m_handle) {
        const QByteArray l = left.toUtf8();
        const QByteArray b = bottom.toUtf8();
        const QByteArray r = right.toUtf8();
        axon3d_set_axis_titles(m_handle, l.constData(), b.constData(), r.constData());
    }
    update();
}

void Axon3DWidget::clearOverlays()
{
    if (m_handle) {
        axon3d_clear_overlays(m_handle);
    }
    update();
}

bool Axon3DWidget::addOverlayPolyline(const double* xyz, unsigned count,
                                      float r, float g, float b, float a, float width)
{
    if (!m_handle) {
        return false;
    }
    const int rc = axon3d_add_overlay_polyline(m_handle, xyz, count, r, g, b, a, width);
    update();
    return rc == 0;
}

bool Axon3DWidget::savePng(const QString& path)
{
    return grabFramebuffer().save(path, "PNG");
}

void Axon3DWidget::mousePressEvent(QMouseEvent* e)
{
    m_lastPos = e->pos();
}

void Axon3DWidget::mouseMoveEvent(QMouseEvent* e)
{
    const QPoint d = e->pos() - m_lastPos;
    m_lastPos = e->pos();
    if (!(e->buttons() & Qt::LeftButton) || !mouseEnabled()) {
        return;
    }
    if (m_faceWall) {
        m_wallSkew += d.x() * 0.25;
        m_wallOpen -= d.y() * 0.002;
        m_wallHeight = std::max(0.2, m_wallHeight - d.y() * 0.002);
        setWallView(m_wallSkew, m_wallOpen, m_wallHeight);
    } else {
        m_xRot += d.y() * 0.4;
        m_zRot += d.x() * 0.4;
        setRotation(m_xRot, m_yRot, m_zRot);
    }
}

void Axon3DWidget::wheelEvent(QWheelEvent* e)
{
    if (!mouseEnabled()) {
        return;
    }
    const double steps = e->angleDelta().y() / 120.0;
    m_zoom = std::max(0.05, m_zoom * std::pow(1.1, steps));
    setZoom(m_zoom);
}
