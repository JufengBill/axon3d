#ifndef AXON3D_WIDGET_H_
#define AXON3D_WIDGET_H_

#include <QColor>
#include <QImage>
#include <QOpenGLWidget>
#include <QOpenGLFunctions>
#include <QPoint>
#include <QString>
#include <QStringList>
#include <QVector>
#include <memory>
#include <vector>

#include <QOpenGLBuffer>
#include <QOpenGLShaderProgram>
#include <QOpenGLTexture>
#include <QOpenGLVertexArrayObject>

struct Axon3DHandle;

/**
 * Property-driven Qt host for Axon3D.
 * Typical use: new → set properties → loadGrid → show.
 */
class Axon3DWidget : public QOpenGLWidget, protected QOpenGLFunctions
{
    Q_OBJECT
    Q_PROPERTY(ViewMode viewMode READ viewMode WRITE setViewMode NOTIFY viewChanged)
    Q_PROPERTY(double wallSkew READ wallSkew WRITE setWallSkew NOTIFY viewChanged)
    Q_PROPERTY(double wallFloorOpen READ wallFloorOpen WRITE setWallFloorOpen NOTIFY viewChanged)
    Q_PROPERTY(double wallHeight READ wallHeight WRITE setWallHeight NOTIFY viewChanged)
    Q_PROPERTY(double xRotation READ xRotation WRITE setXRotation NOTIFY viewChanged)
    Q_PROPERTY(double yRotation READ yRotation WRITE setYRotation NOTIFY viewChanged)
    Q_PROPERTY(double zRotation READ zRotation WRITE setZRotation NOTIFY viewChanged)
    Q_PROPERTY(double zoom READ zoom WRITE setZoom NOTIFY viewChanged)
    Q_PROPERTY(bool ortho READ ortho WRITE setOrtho NOTIFY appearanceChanged)
    Q_PROPERTY(QColor backgroundColor READ backgroundColor WRITE setBackgroundColor NOTIFY appearanceChanged)
    Q_PROPERTY(QColor leftWallColor READ leftWallColor WRITE setLeftWallColor NOTIFY appearanceChanged)
    Q_PROPERTY(QColor backWallColor READ backWallColor WRITE setBackWallColor NOTIFY appearanceChanged)
    Q_PROPERTY(QColor floorWallColor READ floorWallColor WRITE setFloorWallColor NOTIFY appearanceChanged)
    Q_PROPERTY(QColor boxEdgeColor READ boxEdgeColor WRITE setBoxEdgeColor NOTIFY appearanceChanged)
    Q_PROPERTY(QColor gridLineColor READ gridLineColor WRITE setGridLineColor NOTIFY appearanceChanged)
    Q_PROPERTY(QColor axisNumberColor READ axisNumberColor WRITE setAxisNumberColor NOTIFY appearanceChanged)
    Q_PROPERTY(int plotStyle READ plotStyle WRITE setPlotStyle NOTIFY appearanceChanged)
    Q_PROPERTY(int floorStyle READ floorStyle WRITE setFloorStyle NOTIFY appearanceChanged)
    Q_PROPERTY(int coordStyle READ coordStyle WRITE setCoordStyle NOTIFY appearanceChanged)
    Q_PROPERTY(bool legendVisible READ legendVisible WRITE setLegendVisible NOTIFY appearanceChanged)
    Q_PROPERTY(int legendLayout READ legendLayout WRITE setLegendLayout NOTIFY appearanceChanged)
    Q_PROPERTY(unsigned legendMajors READ legendMajors WRITE setLegendMajors NOTIFY appearanceChanged)
    Q_PROPERTY(double legendWallThickness READ legendWallThickness WRITE setLegendWallThickness NOTIFY appearanceChanged)
    Q_PROPERTY(unsigned gridSides READ gridSides WRITE setGridSides NOTIFY appearanceChanged)
    Q_PROPERTY(unsigned boxEdges READ boxEdges WRITE setBoxEdges NOTIFY appearanceChanged)
    Q_PROPERTY(QString axisTitleLeft READ axisTitleLeft WRITE setAxisTitleLeft NOTIFY appearanceChanged)
    Q_PROPERTY(QString axisTitleBottom READ axisTitleBottom WRITE setAxisTitleBottom NOTIFY appearanceChanged)
    Q_PROPERTY(QString axisTitleRight READ axisTitleRight WRITE setAxisTitleRight NOTIFY appearanceChanged)
    Q_PROPERTY(unsigned meshStride READ meshStride WRITE setMeshStride NOTIFY appearanceChanged)
    Q_PROPERTY(bool mouseEnabled READ mouseEnabled WRITE setMouseEnabled NOTIFY appearanceChanged)
    Q_PROPERTY(bool perfHudVisible READ perfHudVisible WRITE setPerfHudVisible NOTIFY appearanceChanged)

public:
    enum ViewMode {
        FreeOrbit = 0,
        FaceWall = 1
    };
    Q_ENUM(ViewMode)

    enum PlotStyle {
        PlotNone = 0,
        Filled = 1,
        FilledMesh = 2,
        Wireframe = 3,
        Points = 4,
        PacketLines = 5
    };
    Q_ENUM(PlotStyle)

    enum CoordStyle {
        CoordNone = 0,
        Box = 1,
        Frame = 2
    };
    Q_ENUM(CoordStyle)

    enum LegendLayout {
        LegendAuto = 0,
        LegendLeft = 1,
        LegendRight = 2,
        LegendAxisAttached = 3
    };
    Q_ENUM(LegendLayout)

    /** GridSides bits (match axon3d.h). */
    enum GridSideFlag {
        GridFloor = 1 << 0,
        GridLeft = 1 << 1,
        GridBack = 1 << 2,
        GridRight = 1 << 3,
        GridFront = 1 << 4,
        GridTop = 1 << 5,
        GridDefaultWalls = GridFloor | GridLeft | GridBack
    };
    Q_ENUM(GridSideFlag)

    /** Cuboid edge bits (12). OPEN_SILHOUETTE = top-front + top-right + front-right vertical. */
    enum BoxEdgeFlag {
        EdgeBottomFront = 1 << 0,
        EdgeBottomRight = 1 << 1,
        EdgeBottomBack = 1 << 2,
        EdgeBottomLeft = 1 << 3,
        EdgeTopFront = 1 << 4,
        EdgeTopRight = 1 << 5,
        EdgeTopBack = 1 << 6,
        EdgeTopLeft = 1 << 7,
        EdgeVertFrontLeft = 1 << 8,
        EdgeVertFrontRight = 1 << 9,
        EdgeVertBackRight = 1 << 10,
        EdgeVertBackLeft = 1 << 11,
        EdgeAll = 0x0fff,
        EdgeOpenSilhouette = EdgeTopFront | EdgeTopRight | EdgeVertFrontRight,
        EdgeOpenIsometric = EdgeAll & ~EdgeOpenSilhouette
    };
    Q_ENUM(BoxEdgeFlag)

    explicit Axon3DWidget(QWidget* parent = nullptr);
    ~Axon3DWidget() override;

    Axon3DHandle* handle() const { return m_handle; }

    bool loadGrid(const double* z, unsigned cols, unsigned rows,
                  double xmin, double xmax, double ymin, double ymax);
    bool loadXyzGrid(const double* x, const double* y, const double* z,
                     unsigned cols, unsigned rows);
    bool setColormapRgba(const float* rgba, unsigned count);
    void clearOverlays();
    bool addOverlayPolyline(const double* xyz, unsigned count,
                            float r, float g, float b, float a = 1.f, float width = 2.f);

    ViewMode viewMode() const;
    void setViewMode(ViewMode mode);
    /** Convenience aliases for FaceWall on/off. */
    void setFaceWall(bool on);
    void setWallView(double skewDeg, double floorOpen, double wallHeight);

    double wallSkew() const { return m_wallSkew; }
    void setWallSkew(double v);
    double wallFloorOpen() const { return m_wallOpen; }
    void setWallFloorOpen(double v);
    double wallHeight() const { return m_wallHeight; }
    void setWallHeight(double v);

    double xRotation() const { return m_xRot; }
    void setXRotation(double v);
    double yRotation() const { return m_yRot; }
    void setYRotation(double v);
    double zRotation() const { return m_zRot; }
    void setZRotation(double v);
    void setRotation(double x, double y, double z);

    double zoom() const { return m_zoom; }
    void setZoom(double z);

    bool ortho() const;
    void setOrtho(bool on);
    void setViewportShift(double x, double y);
    void setScale(double x, double y, double z);

    QColor backgroundColor() const { return m_bg; }
    void setBackgroundColor(const QColor& c);
    QColor leftWallColor() const { return m_leftWall; }
    void setLeftWallColor(const QColor& c);
    QColor backWallColor() const { return m_backWall; }
    void setBackWallColor(const QColor& c);
    QColor floorWallColor() const { return m_floorWall; }
    void setFloorWallColor(const QColor& c);
    QColor boxEdgeColor() const { return m_edge; }
    void setBoxEdgeColor(const QColor& c);
    QColor gridLineColor() const { return m_grid; }
    void setGridLineColor(const QColor& c);
    QColor axisNumberColor() const { return m_numberColor; }
    void setAxisNumberColor(const QColor& c);

    /** majors = requested major interval count (Qwt Axis::setMajors parity). */
    void setAxisMajors(int axis, unsigned majors);
    unsigned axisMajors(int axis) const;
    /** Qwt-style {1,2,5}×10^n tick values for an axis (from hull + majors/log). */
    QVector<double> axisTickValues(int axis) const;
    /** Same autoscale without a loaded hull (host may pass explicit range). */
    static QVector<double> majorTickValues(double min, double max, unsigned majors, bool isLog);
    /** Host-formatted tick strings (Qwt HyLinearTicScale / Prefixed). Empty → engine default. */
    void setAxisTickLabels(int axis, const QStringList& labels);
    QStringList axisTickLabels(int axis) const;

    int plotStyle() const;
    void setPlotStyle(int style);
    int floorStyle() const;
    void setFloorStyle(int style);
    int coordStyle() const;
    void setCoordStyle(int style);

    void setAxisLog(int axis, bool isLog);

    bool legendVisible() const;
    void setLegendVisible(bool on);
    int legendLayout() const;
    void setLegendLayout(int layout);
    unsigned legendMajors() const;
    void setLegendMajors(unsigned majors);
    double legendWallThickness() const;
    void setLegendWallThickness(double frac);

    unsigned gridSides() const;
    void setGridSides(unsigned sides);

    unsigned boxEdges() const;
    void setBoxEdges(unsigned edges);
    /** Hide the three open-side edges marked in isometric waterfall (top-front / top-right / front-right). */
    void setHideOpenSilhouette(bool hide);

    QString axisTitleLeft() const { return m_titleLeft; }
    void setAxisTitleLeft(const QString& t);
    QString axisTitleBottom() const { return m_titleBottom; }
    void setAxisTitleBottom(const QString& t);
    QString axisTitleRight() const { return m_titleRight; }
    void setAxisTitleRight(const QString& t);
    void setAxisTitles(const QString& left, const QString& bottom, const QString& right);

    unsigned meshStride() const;
    void setMeshStride(unsigned stride);

    void setMouseEnabled(bool on);
    bool mouseEnabled() const;
    bool meshNeedsRebuild() const;

    void setPerfHudVisible(bool on);
    bool perfHudVisible() const { return m_hudVisible; }
    double lastPaintMs() const { return m_lastPaintMs; }
    double avgPaintMs() const { return m_avgPaintMs; }
    bool lastRebuildThisFrame() const { return m_lastRebuild; }

    bool savePng(const QString& path);

    /** World → widget pixels (Qt top-left). */
    bool mapWorldToWidget(double x, double y, double z, double* outPx, double* outPy) const;
    /** Widget pixel → world ray (near/far). */
    bool mapWidgetToRay(double widgetX, double widgetY,
                        double* nearX, double* nearY, double* nearZ,
                        double* farX, double* farY, double* farZ) const;
    /** Column-major modelview[16], projection[16], viewport[4] for gluProject/UnProject. */
    bool getViewMatrices(double model[16], double proj[16], int viewport[4]) const;
    bool hull(double* minX, double* minY, double* minZ,
              double* maxX, double* maxY, double* maxZ) const;

signals:
    void viewChanged();
    void appearanceChanged();

protected:
    void initializeGL() override;
    void paintGL() override;
    void resizeGL(int w, int h) override;
    void mousePressEvent(QMouseEvent* e) override;
    void mouseMoveEvent(QMouseEvent* e) override;
    void wheelEvent(QWheelEvent* e) override;

private:
    /** Qwt Label analogue: rasterize once, reuse texture while dragging the view. */
    struct CachedLabel {
        QString text;
        QImage image;
        std::unique_ptr<QOpenGLTexture> texture;
        enum Kind { ScreenTitle, WorldTick } kind = WorldTick;
        double angleDeg = 0.0;
        double relX = 0.0;   // screen title (GL y-up fraction)
        double relYGl = 0.0;
        double wx = 0.0;     // world tick
        double wy = 0.0;
        double wz = 0.0;
        float anchorOx = 0.f; // pixel offset after project / center
        float anchorOy = 0.f;
        bool centerX = false;
        float x = 0.f;
        float y = 0.f;
    };

    static void* resolveProc(const char* name);
    void ensureLabelPipeline();
    void drawAxisLabelsQwtStyle();
    void rebuildLabelCache();
    void updateLabelPositions();
    void invalidateLabelCache();
    static QImage rasterizeLabel(const QString& text, const QFont& font,
                                 const QColor& color, double angleDeg);
    void applyWallView();
    void applyRotation();
    bool legendOnLeft() const;
    bool legendAxisAttached() const;

    Axon3DHandle* m_handle = nullptr;
    bool m_glReady = false;
    bool m_faceWall = false;
    bool m_hudVisible = false;
    bool m_labelPipeReady = false;
    bool m_labelCacheDirty = true;
    std::unique_ptr<QOpenGLShaderProgram> m_labelProg;
    std::unique_ptr<QOpenGLVertexArrayObject> m_labelVao;
    std::unique_ptr<QOpenGLBuffer> m_labelVbo;
    std::vector<CachedLabel> m_labelCache;
    QPoint m_lastPos;
    double m_xRot = 30.0;
    double m_yRot = 0.0;
    double m_zRot = 45.0;
    double m_zoom = 1.0;
    double m_wallSkew = 1.0;
    double m_wallOpen = 0.55;
    double m_wallHeight = 1.0;
    QColor m_bg = QColor(255, 255, 255);
    // Match QwtPlot3D OROS: glColor4d(0.75, 0.78, 0.85, 0.22)
    QColor m_leftWall = QColor::fromRgbF(0.75, 0.78, 0.85, 0.22);
    QColor m_backWall = QColor::fromRgbF(0.75, 0.78, 0.85, 0.22);
    QColor m_floorWall = QColor::fromRgbF(0.75, 0.78, 0.85, 0.0);
    QColor m_edge = QColor(220, 220, 220);
    QColor m_grid = QColor(140, 140, 150);
    QColor m_numberColor = QColor(13, 13, 13);
    QString m_titleLeft;
    QString m_titleBottom;
    QString m_titleRight;
    QStringList m_tickLabels[3];

    double m_lastPaintMs = 0.0;
    double m_avgPaintMs = 0.0;
    bool m_lastRebuild = false;
    int m_paintCount = 0;
};

#endif
