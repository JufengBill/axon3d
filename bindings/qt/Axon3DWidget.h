#ifndef AXON3D_WIDGET_H_
#define AXON3D_WIDGET_H_

#include <QOpenGLWidget>
#include <QOpenGLFunctions>
#include <QPoint>
#include <QString>

struct Axon3DHandle;

/**
 * Thin Qt host: owns the GL context, forwards paint/resize/events to Axon3D.
 * Screen axis titles and optional perf HUD are drawn with QPainter.
 */
class Axon3DWidget : public QOpenGLWidget, protected QOpenGLFunctions
{
    Q_OBJECT
public:
    explicit Axon3DWidget(QWidget* parent = nullptr);
    ~Axon3DWidget() override;

    Axon3DHandle* handle() const { return m_handle; }

    bool loadGrid(const double* z, unsigned cols, unsigned rows,
                  double xmin, double xmax, double ymin, double ymax);
    /** Non-uniform X (cols) / Y (rows) + Z row-major cols*rows. */
    bool loadXyzGrid(const double* x, const double* y, const double* z,
                     unsigned cols, unsigned rows);
    void setFaceWall(bool on);
    void setWallView(double skewDeg, double floorOpen, double wallHeight);
    void setRotation(double x, double y, double z);
    void setZoom(double z);
    double zoom() const { return m_zoom; }
    void setOrtho(bool on);
    void setViewportShift(double x, double y);
    void setScale(double x, double y, double z);
    void setMeshStride(unsigned stride);
    void setPlotStyle(int style);
    void setFloorStyle(int style);
    void setCoordStyle(int style);
    void setAxisLog(int axis, bool isLog);
    /** RGBA floats, length count*4 (or count entries of rgba quads). */
    bool setColormapRgba(const float* rgba, unsigned count);
    void setLegendVisible(bool on);
    void setMouseEnabled(bool on);
    bool mouseEnabled() const;
    bool meshNeedsRebuild() const;
    void setAxisTitles(const QString& left, const QString& bottom, const QString& right);
    void clearOverlays();
    bool addOverlayPolyline(const double* xyz, unsigned count,
                            float r, float g, float b, float a = 1.f, float width = 2.f);

    /** On-screen perf overlay (paint ms, rebuild, verts). Default on. */
    void setPerfHudVisible(bool on);
    bool perfHudVisible() const { return m_hudVisible; }
    double lastPaintMs() const { return m_lastPaintMs; }
    double avgPaintMs() const { return m_avgPaintMs; }
    bool lastRebuildThisFrame() const { return m_lastRebuild; }

    /** Save framebuffer to PNG. */
    bool savePng(const QString& path);

signals:
    void viewChanged();

protected:
    void initializeGL() override;
    void paintGL() override;
    void resizeGL(int w, int h) override;
    void mousePressEvent(QMouseEvent* e) override;
    void mouseMoveEvent(QMouseEvent* e) override;
    void wheelEvent(QWheelEvent* e) override;
    void paintEvent(QPaintEvent* e) override;

private:
    static void* resolveProc(const char* name);
    void drawPerfHud(QPainter& p);

    Axon3DHandle* m_handle = nullptr;
    bool m_glReady = false;
    bool m_faceWall = false;
    bool m_hudVisible = true;
    QPoint m_lastPos;
    double m_xRot = 30.0;
    double m_yRot = 0.0;
    double m_zRot = 45.0;
    double m_zoom = 1.0;
    double m_wallSkew = 35.0;
    double m_wallOpen = 0.35;
    double m_wallHeight = 1.0;
    QString m_titleLeft;
    QString m_titleBottom;
    QString m_titleRight;

    double m_lastPaintMs = 0.0;
    double m_avgPaintMs = 0.0;
    bool m_lastRebuild = false;
    int m_paintCount = 0;
};

#endif
