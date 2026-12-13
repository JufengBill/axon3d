#include "Axon3DWidget.h"

#include <QElapsedTimer>
#include <QImage>
#include <QMouseEvent>
#include <QPainter>
#include <QPixmap>
#include <QOpenGLBuffer>
#include <QOpenGLContext>
#include <QOpenGLShaderProgram>
#include <QOpenGLTexture>
#include <QOpenGLVertexArrayObject>
#include <QTransform>
#include <QVector>
#include <QVector2D>
#include <QWheelEvent>
#include <cmath>

#include "../cpp/axon3d.h"

Axon3DWidget::Axon3DWidget(QWidget* parent)
    : QOpenGLWidget(parent)
{
    m_handle = axon3d_create();
    setMouseTracking(true);
    setFocusPolicy(Qt::StrongFocus);
    m_bg = QColor(255, 255, 255);
    if (m_handle) {
        axon3d_set_coord_style(m_handle, Box);
        axon3d_set_legend_visible(m_handle, 1);
        axon3d_set_legend_layout(m_handle, LegendAuto);
        axon3d_set_grid_sides(m_handle, GridDefaultWalls);
        axon3d_set_background_rgba(
            m_handle,
            static_cast<float>(m_bg.redF()),
            static_cast<float>(m_bg.greenF()),
            static_cast<float>(m_bg.blueF()),
            static_cast<float>(m_bg.alphaF()));
        auto pushWall = [this](int which, const QColor& c) {
            axon3d_set_wall_color_rgba(
                m_handle, which,
                static_cast<float>(c.redF()),
                static_cast<float>(c.greenF()),
                static_cast<float>(c.blueF()),
                static_cast<float>(c.alphaF()));
        };
        pushWall(0, m_leftWall);
        pushWall(1, m_backWall);
        pushWall(2, m_floorWall);
        pushWall(3, m_edge);
        pushWall(4, m_grid);
        axon3d_set_view_mode(m_handle, FreeOrbit);
        axon3d_set_wall_view(m_handle, m_wallSkew, m_wallOpen, m_wallHeight);
        axon3d_set_rotation(m_handle, m_xRot, m_yRot, m_zRot);
        axon3d_set_zoom(m_handle, m_zoom);
    }
}

Axon3DWidget::~Axon3DWidget()
{
    makeCurrent();
    m_labelCache.clear();
    m_labelProg.reset();
    m_labelVao.reset();
    m_labelVbo.reset();
    m_labelPipeReady = false;
    m_labelCacheDirty = true;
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
        axon3d_set_background_rgba(
            m_handle,
            static_cast<float>(m_bg.redF()),
            static_cast<float>(m_bg.greenF()),
            static_cast<float>(m_bg.blueF()),
            static_cast<float>(m_bg.alphaF()));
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
    // Keep FFI viewport aligned with widget logical size (device px ÷ dpr).
    if (width() > 1 && height() > 1) {
        const qreal dpr = devicePixelRatioF();
        axon3d_resize(
            m_handle,
            static_cast<int>(std::lround(width() * dpr)),
            static_cast<int>(std::lround(height() * dpr)),
            static_cast<float>(dpr));
    }
    m_lastRebuild = axon3d_mesh_needs_rebuild(m_handle) != 0;
    QElapsedTimer timer;
    timer.start();
    axon3d_paint(m_handle);
    // Include label blit (and rare cache rebuild) so paint_ms matches what the user feels.
    drawAxisLabelsQwtStyle();
    m_lastPaintMs = timer.nsecsElapsed() / 1e6;
    constexpr double kAlpha = 0.15;
    m_avgPaintMs = (m_paintCount == 0)
        ? m_lastPaintMs
        : (m_avgPaintMs * (1.0 - kAlpha) + m_lastPaintMs * kAlpha);
    ++m_paintCount;
}

bool Axon3DWidget::legendAxisAttached() const
{
    if (!m_handle) {
        return false;
    }
    const int layout = axon3d_get_legend_layout(m_handle);
    if (layout == LegendAxisAttached) {
        return true;
    }
    if (layout == LegendAuto) {
        return m_faceWall;
    }
    return false;
}

bool Axon3DWidget::legendOnLeft() const
{
    if (!m_handle) {
        return false;
    }
    const int layout = axon3d_get_legend_layout(m_handle);
    if (layout == LegendLeft) {
        return true;
    }
    if (layout == LegendRight || layout == LegendAxisAttached) {
        return false;
    }
    // Auto: face-wall uses axis-attached (not screen left bar)
    return false;
}

QImage Axon3DWidget::rasterizeLabel(const QString& text, const QFont& font,
                                    const QColor& color, double angleDeg)
{
    if (text.isEmpty()) {
        return {};
    }
    QFontMetrics fm(font);
    const QSize sz = fm.size(Qt::TextSingleLine, text);
    QPixmap pm(std::max(1, sz.width() + 2), std::max(1, sz.height() + 2));
    pm.fill(Qt::transparent);
    {
        QPainter tp(&pm);
        tp.setPen(color);
        tp.setFont(font);
        tp.drawText(1, 1 + fm.ascent(), text);
    }
    if (angleDeg != 0.0) {
        QTransform xf;
        xf.rotate(angleDeg);
        pm = pm.transformed(xf, Qt::SmoothTransformation);
    }
    return pm.toImage().convertToFormat(QImage::Format_RGBA8888);
}

void Axon3DWidget::invalidateLabelCache()
{
    m_labelCacheDirty = true;
}

void Axon3DWidget::ensureLabelPipeline()
{
    if (m_labelPipeReady) {
        return;
    }
    m_labelProg = std::make_unique<QOpenGLShaderProgram>();
    const char* vs =
        "#version 330 core\n"
        "layout(location=0) in vec2 aPos;\n"
        "layout(location=1) in vec2 aUv;\n"
        "uniform vec2 uScreen;\n"
        "out vec2 vUv;\n"
        "void main(){\n"
        "  vec2 ndc = vec2(aPos.x/uScreen.x*2.0-1.0, 1.0-aPos.y/uScreen.y*2.0);\n"
        "  gl_Position = vec4(ndc, 0.0, 1.0);\n"
        "  vUv = aUv;\n"
        "}\n";
    const char* fs =
        "#version 330 core\n"
        "in vec2 vUv;\n"
        "uniform sampler2D uTex;\n"
        "out vec4 frag;\n"
        "void main(){ frag = texture(uTex, vUv); }\n";
    if (!m_labelProg->addShaderFromSourceCode(QOpenGLShader::Vertex, vs)
        || !m_labelProg->addShaderFromSourceCode(QOpenGLShader::Fragment, fs)
        || !m_labelProg->link()) {
        m_labelProg.reset();
        return;
    }
    m_labelVao = std::make_unique<QOpenGLVertexArrayObject>();
    m_labelVao->create();
    m_labelVbo = std::make_unique<QOpenGLBuffer>(QOpenGLBuffer::VertexBuffer);
    m_labelVbo->create();
    m_labelPipeReady = true;
}

void Axon3DWidget::rebuildLabelCache()
{
    m_labelCache.clear();
    const bool lightBg = m_bg.lightness() >= 140;
    const QColor pen = lightBg ? QColor(13, 13, 13) : QColor(240, 240, 240);
    QFont titleFont(QStringLiteral("Microsoft YaHei"), 9, QFont::Normal);
    QFont tickFont(QStringLiteral("Arial"), 9, QFont::Normal);

    auto addTitle = [&](const QString& text, double relX, double relYGl, double angleDeg) {
        if (text.isEmpty()) {
            return;
        }
        QImage img = rasterizeLabel(text, titleFont, pen, angleDeg);
        if (img.isNull()) {
            return;
        }
        CachedLabel c;
        c.text = text;
        c.image = img;
        c.kind = CachedLabel::ScreenTitle;
        c.angleDeg = angleDeg;
        c.relX = relX;
        c.relYGl = relYGl;
        c.centerX = true;
        m_labelCache.push_back(std::move(c));
    };

    addTitle(m_titleLeft, 0.04, 0.52, -90.0);
    addTitle(m_titleBottom, 0.50, 0.06, 0.0);
    addTitle(m_titleRight, 0.96, 0.52, 90.0);

    if (!m_handle) {
        m_labelCacheDirty = false;
        return;
    }

    double xmin = 0, ymin = 0, zmin = 0, xmax = 1, ymax = 1, zmax = 1;
    if (axon3d_hull(m_handle, &xmin, &ymin, &zmin, &xmax, &ymax, &zmax) != 0) {
        m_labelCacheDirty = false;
        return;
    }

    auto formatTick = [](double v, bool isLog) -> QString {
        if (isLog) {
            return (v > 0.0) ? QString::number(v, 'e', 2) : QStringLiteral("0");
        }
        const double a = std::abs(v);
        if (a >= 1e4 || (v != 0.0 && a < 1e-3)) {
            return QString::number(v, 'e', 3);
        }
        return QString::number(v, 'g', 4);
    };
    auto labelFor = [&](int axis, int i, int n, double v, bool isLog) -> QString {
        if (axis >= 0 && axis < 3 && m_tickLabels[axis].size() == n
            && i >= 0 && i < m_tickLabels[axis].size()
            && !m_tickLabels[axis].at(i).isEmpty()) {
            return m_tickLabels[axis].at(i);
        }
        return formatTick(v, isLog);
    };

    auto addTick = [&](const QString& text, double wx, double wy, double wz,
                       float ox, float oy, bool centerX) {
        QImage img = rasterizeLabel(text, tickFont, pen, 0.0);
        if (img.isNull()) {
            return;
        }
        CachedLabel c;
        c.text = text;
        c.image = img;
        c.kind = CachedLabel::WorldTick;
        c.wx = wx;
        c.wy = wy;
        c.wz = wz;
        c.anchorOx = ox;
        c.anchorOy = oy;
        c.centerX = centerX;
        m_labelCache.push_back(std::move(c));
    };

    const bool xLog = axon3d_get_axis_log(m_handle, 0) != 0;
    const bool yLog = axon3d_get_axis_log(m_handle, 1) != 0;
    const bool zLog = axon3d_get_axis_log(m_handle, 2) != 0;
    const QVector<double> xTicks = axisTickValues(0);
    const QVector<double> yTicks = axisTickValues(1);
    const QVector<double> zTicks = axisTickValues(2);

    for (int i = 0; i < xTicks.size(); ++i) {
        const double xv = xTicks.at(i);
        addTick(labelFor(0, i, xTicks.size(), xv, xLog), xv, ymin, zmin, 0.f, 8.f, true);
    }
    for (int i = 0; i < yTicks.size(); ++i) {
        const double yv = yTicks.at(i);
        addTick(labelFor(1, i, yTicks.size(), yv, yLog), xmax, yv, zmin, 10.f, -0.35f, false);
    }

    const bool legendOn = axon3d_get_legend_visible(m_handle) != 0;
    if (!legendOn || !legendAxisAttached()) {
        for (int i = 0; i < zTicks.size(); ++i) {
            const double zv = zTicks.at(i);
            addTick(labelFor(2, i, zTicks.size(), zv, zLog), xmin, ymin, zv, -16.f, -0.35f, false);
        }
    } else if (legendOn && legendAxisAttached()) {
        const QVector<double> legendTicks =
            majorTickValues(zmin, zmax, legendMajors(), zLog);
        const double dx = std::abs(xmax - xmin);
        const double thick = axon3d_get_legend_wall_thickness(m_handle) * dx;
        const double xOuter = xmin - thick;
        for (int i = 0; i < legendTicks.size(); ++i) {
            const double zv = legendTicks.at(i);
            addTick(labelFor(2, i, legendTicks.size(), zv, zLog), xOuter, ymin, zv, -16.f, -0.35f, false);
        }
    }

    for (CachedLabel& c : m_labelCache) {
        c.texture = std::make_unique<QOpenGLTexture>(c.image);
        c.texture->setMinificationFilter(QOpenGLTexture::Linear);
        c.texture->setMagnificationFilter(QOpenGLTexture::Linear);
        c.texture->setWrapMode(QOpenGLTexture::ClampToEdge);
    }
    m_labelCacheDirty = false;
}

void Axon3DWidget::updateLabelPositions()
{
    const double w = static_cast<double>(std::max(1, width()));
    const double h = static_cast<double>(std::max(1, height()));

    for (CachedLabel& c : m_labelCache) {
        const float iw = static_cast<float>(c.image.width());
        const float ih = static_cast<float>(c.image.height());
        if (c.kind == CachedLabel::ScreenTitle) {
            const float cx = static_cast<float>(c.relX * w);
            const float cy = static_cast<float>((1.0 - c.relYGl) * h);
            c.x = cx - iw * 0.5f;
            c.y = cy - ih * 0.5f;
            continue;
        }
        double px = 0.0, py = 0.0;
        if (!m_handle || axon3d_map_world_to_widget(m_handle, c.wx, c.wy, c.wz, &px, &py) != 0) {
            c.x = -10000.f;
            c.y = -10000.f;
            continue;
        }
        if (c.centerX) {
            c.x = static_cast<float>(px) - iw * 0.5f;
            c.y = static_cast<float>(py) + c.anchorOy;
        } else if (c.anchorOx < 0.f) {
            c.x = static_cast<float>(px) - iw + c.anchorOx;
            c.y = static_cast<float>(py) + c.anchorOy * ih;
        } else {
            c.x = static_cast<float>(px) + c.anchorOx;
            c.y = static_cast<float>(py) + c.anchorOy * ih;
        }
    }
}

void Axon3DWidget::drawAxisLabelsQwtStyle()
{
    ensureLabelPipeline();
    if (!m_labelPipeReady || !m_labelProg || !m_labelVao || !m_labelVbo) {
        return;
    }
    if (m_labelCacheDirty) {
        rebuildLabelCache();
    }
    if (m_labelCache.empty()) {
        return;
    }
    updateLabelPositions();

    const float sw = static_cast<float>(std::max(1, width()));
    const float sh = static_cast<float>(std::max(1, height()));

    glDisable(GL_DEPTH_TEST);
    glEnable(GL_BLEND);
    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
    glDisable(GL_CULL_FACE);

    m_labelProg->bind();
    m_labelProg->setUniformValue("uScreen", QVector2D(sw, sh));
    m_labelProg->setUniformValue("uTex", 0);

    m_labelVao->bind();
    m_labelVbo->bind();
    m_labelProg->enableAttributeArray(0);
    m_labelProg->enableAttributeArray(1);
    m_labelProg->setAttributeBuffer(0, GL_FLOAT, 0, 2, 4 * sizeof(float));
    m_labelProg->setAttributeBuffer(1, GL_FLOAT, 2 * sizeof(float), 2, 4 * sizeof(float));

    for (const CachedLabel& c : m_labelCache) {
        if (!c.texture || c.x < -5000.f) {
            continue;
        }
        c.texture->bind();
        const float x0 = c.x;
        const float y0 = c.y;
        const float x1 = c.x + static_cast<float>(c.image.width());
        const float y1 = c.y + static_cast<float>(c.image.height());
        const float verts[] = {
            x0, y0, 0.f, 0.f,
            x1, y0, 1.f, 0.f,
            x1, y1, 1.f, 1.f,
            x0, y0, 0.f, 0.f,
            x1, y1, 1.f, 1.f,
            x0, y1, 0.f, 1.f,
        };
        m_labelVbo->allocate(verts, static_cast<int>(sizeof(verts)));
        glDrawArrays(GL_TRIANGLES, 0, 6);
        c.texture->release();
    }

    m_labelProg->disableAttributeArray(0);
    m_labelProg->disableAttributeArray(1);
    m_labelVbo->release();
    m_labelVao->release();
    m_labelProg->release();
    glDisable(GL_BLEND);
    glEnable(GL_DEPTH_TEST);
}

void Axon3DWidget::setPerfHudVisible(bool on)
{
    m_hudVisible = on;
    emit appearanceChanged();
    update();
}

bool Axon3DWidget::loadGrid(const double* z, unsigned cols, unsigned rows,
                            double xmin, double xmax, double ymin, double ymax)
{
    if (!m_handle) {
        return false;
    }
    const int rc = axon3d_load_grid_f64(m_handle, z, cols, rows, xmin, xmax, ymin, ymax);
    invalidateLabelCache();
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
    invalidateLabelCache();
    update();
    return rc == 0;
}

Axon3DWidget::ViewMode Axon3DWidget::viewMode() const
{
    return m_faceWall ? FaceWall : FreeOrbit;
}

void Axon3DWidget::setViewMode(ViewMode mode)
{
    const bool face = (mode == FaceWall);
    if (m_faceWall == face && m_handle) {
        return;
    }
    m_faceWall = face;
    if (m_handle) {
        axon3d_set_view_mode(m_handle, static_cast<int>(mode));
    }
    update();
    emit viewChanged();
}

void Axon3DWidget::setFaceWall(bool on)
{
    setViewMode(on ? FaceWall : FreeOrbit);
}

void Axon3DWidget::applyWallView()
{
    if (m_handle) {
        axon3d_set_wall_view(m_handle, m_wallSkew, m_wallOpen, m_wallHeight);
    }
    update();
    emit viewChanged();
}

void Axon3DWidget::setWallView(double skewDeg, double floorOpen, double wallHeight)
{
    if (m_wallSkew == skewDeg && m_wallOpen == floorOpen && m_wallHeight == wallHeight) {
        return;
    }
    m_wallSkew = skewDeg;
    m_wallOpen = floorOpen;
    m_wallHeight = wallHeight;
    applyWallView();
}

void Axon3DWidget::setWallSkew(double v)
{
    m_wallSkew = v;
    applyWallView();
}

void Axon3DWidget::setWallFloorOpen(double v)
{
    m_wallOpen = v;
    applyWallView();
}

void Axon3DWidget::setWallHeight(double v)
{
    m_wallHeight = v;
    applyWallView();
}

void Axon3DWidget::applyRotation()
{
    if (m_handle) {
        axon3d_set_rotation(m_handle, m_xRot, m_yRot, m_zRot);
    }
    update();
    emit viewChanged();
}

void Axon3DWidget::setXRotation(double v)
{
    m_xRot = v;
    applyRotation();
}

void Axon3DWidget::setYRotation(double v)
{
    m_yRot = v;
    applyRotation();
}

void Axon3DWidget::setZRotation(double v)
{
    m_zRot = v;
    applyRotation();
}

void Axon3DWidget::setRotation(double x, double y, double z)
{
    if (m_xRot == x && m_yRot == y && m_zRot == z) {
        return;
    }
    m_xRot = x;
    m_yRot = y;
    m_zRot = z;
    applyRotation();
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

bool Axon3DWidget::ortho() const
{
    return m_handle && axon3d_get_ortho(m_handle) != 0;
}

void Axon3DWidget::setOrtho(bool on)
{
    if (m_handle && (axon3d_get_ortho(m_handle) != 0) == on) {
        return;
    }
    if (m_handle) {
        axon3d_set_ortho(m_handle, on ? 1 : 0);
    }
    emit appearanceChanged();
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

void Axon3DWidget::setBackgroundColor(const QColor& c)
{
    m_bg = c;
    invalidateLabelCache();
    if (m_handle) {
        axon3d_set_background_rgba(
            m_handle,
            static_cast<float>(c.redF()),
            static_cast<float>(c.greenF()),
            static_cast<float>(c.blueF()),
            static_cast<float>(c.alphaF()));
    }
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setLeftWallColor(const QColor& c)
{
    m_leftWall = c;
    if (m_handle) {
        axon3d_set_wall_color_rgba(
            m_handle, 0,
            static_cast<float>(c.redF()), static_cast<float>(c.greenF()),
            static_cast<float>(c.blueF()), static_cast<float>(c.alphaF()));
    }
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setBackWallColor(const QColor& c)
{
    m_backWall = c;
    if (m_handle) {
        axon3d_set_wall_color_rgba(
            m_handle, 1,
            static_cast<float>(c.redF()), static_cast<float>(c.greenF()),
            static_cast<float>(c.blueF()), static_cast<float>(c.alphaF()));
    }
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setFloorWallColor(const QColor& c)
{
    m_floorWall = c;
    if (m_handle) {
        axon3d_set_wall_color_rgba(
            m_handle, 2,
            static_cast<float>(c.redF()), static_cast<float>(c.greenF()),
            static_cast<float>(c.blueF()), static_cast<float>(c.alphaF()));
    }
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setBoxEdgeColor(const QColor& c)
{
    m_edge = c;
    if (m_handle) {
        axon3d_set_wall_color_rgba(
            m_handle, 3,
            static_cast<float>(c.redF()), static_cast<float>(c.greenF()),
            static_cast<float>(c.blueF()), static_cast<float>(c.alphaF()));
    }
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setGridLineColor(const QColor& c)
{
    m_grid = c;
    if (m_handle) {
        axon3d_set_wall_color_rgba(
            m_handle, 4,
            static_cast<float>(c.redF()), static_cast<float>(c.greenF()),
            static_cast<float>(c.blueF()), static_cast<float>(c.alphaF()));
    }
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setAxisNumberColor(const QColor& c)
{
    m_numberColor = c;
    invalidateLabelCache();
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setAxisMajors(int axis, unsigned majors)
{
    if (m_handle) {
        axon3d_set_axis_majors(m_handle, axis, majors);
    }
    invalidateLabelCache();
    emit appearanceChanged();
    update();
}

QVector<double> Axon3DWidget::majorTickValues(double min, double max, unsigned majors, bool isLog)
{
    QVector<double> buf(64);
    const uint32_t n = axon3d_major_ticks(
        min, max, majors, isLog ? 1 : 0, buf.data(), static_cast<uint32_t>(buf.size()));
    buf.resize(static_cast<int>(n));
    return buf;
}

QVector<double> Axon3DWidget::axisTickValues(int axis) const
{
    if (!m_handle || axis < 0 || axis > 2) {
        return {};
    }
    QVector<double> buf(64);
    const uint32_t n = axon3d_axis_tick_values(
        m_handle, axis, buf.data(), static_cast<uint32_t>(buf.size()));
    buf.resize(static_cast<int>(n));
    return buf;
}

void Axon3DWidget::setAxisTickLabels(int axis, const QStringList& labels)
{
    if (axis < 0 || axis > 2) {
        return;
    }
    m_tickLabels[axis] = labels;
    invalidateLabelCache();
    if (m_handle) {
        QVector<QByteArray> bytes;
        QVector<const char*> ptrs;
        bytes.reserve(labels.size());
        ptrs.reserve(labels.size());
        for (const QString& s : labels) {
            bytes.push_back(s.toUtf8());
        }
        for (const QByteArray& b : bytes) {
            ptrs.push_back(b.constData());
        }
        axon3d_set_axis_tick_labels(
            m_handle, axis, ptrs.isEmpty() ? nullptr : ptrs.constData(),
            static_cast<uint32_t>(ptrs.size()));
    }
    emit appearanceChanged();
    update();
}

QStringList Axon3DWidget::axisTickLabels(int axis) const
{
    if (axis < 0 || axis > 2) {
        return {};
    }
    return m_tickLabels[axis];
}

unsigned Axon3DWidget::axisMajors(int axis) const
{
    return m_handle ? axon3d_get_axis_majors(m_handle, axis) : 5u;
}

void Axon3DWidget::setMeshStride(unsigned stride)
{
    if (m_handle) {
        axon3d_set_mesh_stride(m_handle, stride);
    }
    emit appearanceChanged();
    update();
}

unsigned Axon3DWidget::meshStride() const
{
    return m_handle ? axon3d_get_mesh_stride(m_handle) : 1u;
}

int Axon3DWidget::plotStyle() const
{
    return m_handle ? axon3d_get_plot_style(m_handle) : Filled;
}

void Axon3DWidget::setPlotStyle(int style)
{
    if (m_handle) {
        axon3d_set_plot_style(m_handle, style);
    }
    emit appearanceChanged();
    update();
}

int Axon3DWidget::floorStyle() const
{
    return m_handle ? axon3d_get_floor_style(m_handle) : 0;
}

void Axon3DWidget::setFloorStyle(int style)
{
    if (m_handle) {
        axon3d_set_floor_style(m_handle, style);
    }
    emit appearanceChanged();
    update();
}

int Axon3DWidget::coordStyle() const
{
    return m_handle ? axon3d_get_coord_style(m_handle) : Box;
}

void Axon3DWidget::setCoordStyle(int style)
{
    if (m_handle) {
        axon3d_set_coord_style(m_handle, style);
    }
    emit appearanceChanged();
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

bool Axon3DWidget::legendVisible() const
{
    return m_handle && axon3d_get_legend_visible(m_handle) != 0;
}

void Axon3DWidget::setLegendVisible(bool on)
{
    if (m_handle) {
        axon3d_set_legend_visible(m_handle, on ? 1 : 0);
    }
    invalidateLabelCache();
    emit appearanceChanged();
    update();
}

int Axon3DWidget::legendLayout() const
{
    return m_handle ? axon3d_get_legend_layout(m_handle) : LegendAuto;
}

void Axon3DWidget::setLegendLayout(int layout)
{
    if (m_handle) {
        axon3d_set_legend_layout(m_handle, layout);
    }
    invalidateLabelCache();
    emit appearanceChanged();
    update();
}

unsigned Axon3DWidget::legendMajors() const
{
    return m_handle ? axon3d_get_legend_majors(m_handle) : 5u;
}

void Axon3DWidget::setLegendMajors(unsigned majors)
{
    if (m_handle) {
        axon3d_set_legend_majors(m_handle, majors);
    }
    invalidateLabelCache();
    emit appearanceChanged();
    update();
}

double Axon3DWidget::legendWallThickness() const
{
    return m_handle ? axon3d_get_legend_wall_thickness(m_handle) : 0.01;
}

void Axon3DWidget::setLegendWallThickness(double frac)
{
    if (m_handle) {
        axon3d_set_legend_wall_thickness(m_handle, frac);
    }
    emit appearanceChanged();
    update();
}

unsigned Axon3DWidget::gridSides() const
{
    return m_handle ? axon3d_get_grid_sides(m_handle) : static_cast<unsigned>(GridDefaultWalls);
}

void Axon3DWidget::setGridSides(unsigned sides)
{
    if (m_handle) {
        axon3d_set_grid_sides(m_handle, sides);
    }
    emit appearanceChanged();
    update();
}

unsigned Axon3DWidget::boxEdges() const
{
    return m_handle ? axon3d_get_box_edges(m_handle) : static_cast<unsigned>(EdgeAll);
}

void Axon3DWidget::setBoxEdges(unsigned edges)
{
    if (m_handle) {
        axon3d_set_box_edges(m_handle, edges);
    }
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setHideOpenSilhouette(bool hide)
{
    setBoxEdges(hide ? static_cast<unsigned>(EdgeOpenIsometric)
                     : static_cast<unsigned>(EdgeAll));
}

void Axon3DWidget::setAxisTitleLeft(const QString& t)
{
    setAxisTitles(t, m_titleBottom, m_titleRight);
}

void Axon3DWidget::setAxisTitleBottom(const QString& t)
{
    setAxisTitles(m_titleLeft, t, m_titleRight);
}

void Axon3DWidget::setAxisTitleRight(const QString& t)
{
    setAxisTitles(m_titleLeft, m_titleBottom, t);
}

void Axon3DWidget::setAxisTitles(const QString& left, const QString& bottom, const QString& right)
{
    m_titleLeft = left;
    m_titleBottom = bottom;
    m_titleRight = right;
    invalidateLabelCache();
    if (m_handle) {
        const QByteArray l = left.toUtf8();
        const QByteArray b = bottom.toUtf8();
        const QByteArray r = right.toUtf8();
        axon3d_set_axis_titles(m_handle, l.constData(), b.constData(), r.constData());
    }
    emit appearanceChanged();
    update();
}

void Axon3DWidget::setMouseEnabled(bool on)
{
    if (m_handle) {
        axon3d_set_mouse_enabled(m_handle, on ? 1 : 0);
    }
    emit appearanceChanged();
}

bool Axon3DWidget::mouseEnabled() const
{
    return m_handle && axon3d_mouse_enabled(m_handle) != 0;
}

bool Axon3DWidget::meshNeedsRebuild() const
{
    return m_handle && axon3d_mesh_needs_rebuild(m_handle) != 0;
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

bool Axon3DWidget::mapWorldToWidget(double x, double y, double z, double* outPx, double* outPy) const
{
    if (!m_handle || !outPx || !outPy) {
        return false;
    }
    return axon3d_map_world_to_widget(m_handle, x, y, z, outPx, outPy) == 0;
}

bool Axon3DWidget::mapWidgetToRay(double widgetX, double widgetY,
                                  double* nearX, double* nearY, double* nearZ,
                                  double* farX, double* farY, double* farZ) const
{
    if (!m_handle || !nearX || !nearY || !nearZ || !farX || !farY || !farZ) {
        return false;
    }
    return axon3d_map_widget_to_ray(
               m_handle, widgetX, widgetY, nearX, nearY, nearZ, farX, farY, farZ)
        == 0;
}

bool Axon3DWidget::getViewMatrices(double model[16], double proj[16], int viewport[4]) const
{
    if (!m_handle || !model || !proj || !viewport) {
        return false;
    }
    return axon3d_get_view_matrices(m_handle, model, proj, viewport) == 0;
}

bool Axon3DWidget::hull(double* minX, double* minY, double* minZ,
                        double* maxX, double* maxY, double* maxZ) const
{
    if (!m_handle || !minX || !minY || !minZ || !maxX || !maxY || !maxZ) {
        return false;
    }
    return axon3d_hull(m_handle, minX, minY, minZ, maxX, maxY, maxZ) == 0;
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
