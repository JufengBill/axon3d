#if defined(_MSC_VER) /* MSVC Compiler */
#pragma warning ( disable : 4305 )
#pragma warning ( disable : 4786 )
#endif

#include "qwt3d_plot.h"
#include "qwt3d_enrichment.h"
#include <cmath>


using namespace Qwt3D;
	
/*!
  This should be the first call in your derived classes constructors.  
*/
#if QT_VERSION < 0x040000
Plot3D::Plot3D( QWidget* parent, const char* name )
    : QGLWidget( parent, name )
#else
Plot3D::Plot3D( QWidget * parent, const QGLWidget * shareWidget)
    : QGLWidget( parent, shareWidget) 
#endif
{  
  initializedGL_ = false;
  renderpixmaprequest_ = false;
  xRot_ = yRot_ = zRot_ = 0.0;		// default object rotation
  
	xShift_ = yShift_ = zShift_ = xVPShift_ = yVPShift_ = 0.0;
	xScale_ = yScale_ = zScale_ = 1.0;
	zoom_ = 1;
	ortho_ = true;
	orosFaceWall_ = false;
	orosDepthSkew_ = 35.0;
	orosFloorOpen_ = 0.55;
	orosWallHeight_ = 1.0;
	plotstyle_ = FILLEDMESH;
  userplotstyle_p = 0;
	shading_ = GOURAUD;
	floorstyle_ = NOFLOOR;
	isolines_ = 10;
	displaylegend_ = false;
	smoothdatamesh_p = false;
  actualData_p = 0;
  overlayDrawable_ = nullptr;

	lastMouseMovePosition_ = QPoint(0,0);
	mpressed_ = false;
	mouse_input_enabled_ = true;

	setPolygonOffset(0.5);
	setMeshColor(RGBA(0.0,0.0,0.0));
	setMeshLineWidth(1);
	setBackgroundColor(RGBA(1.0,1.0,1.0,1.0));

	displaylists_p = std::vector<GLuint>(DisplayListSize);
	for (unsigned k=0; k!=displaylists_p.size(); ++k)
	{
		displaylists_p[k] = 0;
	}

	datacolor_p = new StandardColor(this, 100);
	title_.setFont("Courier", 16, QFont::Bold);
	title_.setString("");
	axisTitleLeft_.setFont("Courier", 12, QFont::Normal);
	axisTitleBottom_.setFont("Courier", 12, QFont::Normal);
	axisTitleRight_.setFont("Courier", 12, QFont::Normal);
	axisTitleLeft_.setString("");
	axisTitleBottom_.setString("");
	axisTitleRight_.setString("");
	axisTitleLeft_.setAngle(-90.0);
	axisTitleRight_.setAngle(90.0);

	setTitlePosition(0.95);
	
  kbd_input_enabled_ = true;

#if QT_VERSION < 0x040000
  setFocusPolicy(QWidget::StrongFocus);
  assignMouse(Qt::LeftButton, 
							Qt::LeftButton | Qt::ShiftButton,
							Qt::LeftButton, 
							Qt::LeftButton | Qt::AltButton, 
							Qt::LeftButton | Qt::AltButton, 
							Qt::LeftButton | Qt::AltButton | Qt::ShiftButton,
							Qt::LeftButton | Qt::AltButton | Qt::ControlButton,
							Qt::LeftButton | Qt::ControlButton, 
							Qt::LeftButton | Qt::ControlButton);


  assignKeyboard(Qt::Key_Down, Qt::Key_Up,
    Qt::ShiftButton + Qt::Key_Right, Qt::ShiftButton + Qt::Key_Left,
    Qt::Key_Right, Qt::Key_Left,
    Qt::AltButton + Qt::Key_Right, Qt::AltButton + Qt::Key_Left,
    Qt::AltButton + Qt::Key_Down, Qt::AltButton + Qt::Key_Up,
    Qt::AltButton + Qt::ShiftButton + Qt::Key_Down, Qt::AltButton + Qt::ShiftButton + Qt::Key_Up,
    Qt::AltButton + Qt::ControlButton + Qt::Key_Down, Qt::AltButton + Qt::ControlButton + Qt::Key_Up,
    Qt::ControlButton + Qt::Key_Right, Qt::ControlButton + Qt::Key_Left,
    Qt::ControlButton + Qt::Key_Down, Qt::ControlButton + Qt::Key_Up
   );
#else
  setFocusPolicy(Qt::StrongFocus);
  assignMouse(Qt::LeftButton, 
							MouseState(Qt::LeftButton, Qt::ShiftModifier),
							Qt::LeftButton, 
							MouseState(Qt::LeftButton, Qt::AltModifier), 
							MouseState(Qt::LeftButton, Qt::AltModifier), 
							MouseState(Qt::LeftButton, Qt::AltModifier | Qt::ShiftModifier),
							MouseState(Qt::LeftButton, Qt::AltModifier | Qt::ControlModifier),
							MouseState(Qt::LeftButton, Qt::ControlModifier), 
							MouseState(Qt::LeftButton, Qt::ControlModifier)
              );


  assignKeyboard(Qt::Key_Down, Qt::Key_Up,
    KeyboardState(Qt::Key_Right, Qt::ShiftModifier), KeyboardState(Qt::Key_Left, Qt::ShiftModifier),
    Qt::Key_Right, Qt::Key_Left,
    KeyboardState(Qt::Key_Right, Qt::AltModifier), KeyboardState(Qt::Key_Left, Qt::AltModifier),
    KeyboardState(Qt::Key_Down, Qt::AltModifier), KeyboardState(Qt::Key_Up, Qt::AltModifier),
    KeyboardState(Qt::Key_Down, Qt::AltModifier|Qt::ShiftModifier), KeyboardState(Qt::Key_Up, Qt::AltModifier|Qt::ShiftModifier),
    KeyboardState(Qt::Key_Down, Qt::AltModifier|Qt::ControlModifier), KeyboardState(Qt::Key_Up, Qt::AltModifier|Qt::ControlModifier),
    KeyboardState(Qt::Key_Right, Qt::ControlModifier), KeyboardState(Qt::Key_Left, Qt::ControlModifier),
    KeyboardState(Qt::Key_Down, Qt::ControlModifier), KeyboardState(Qt::Key_Up, Qt::ControlModifier)
   );
#endif
  setKeySpeed(3,5,5);

	legend_.setLimits(0, 100);
	legend_.setMajors(10);
	legend_.setMinors(2);
	legend_.setOrientation(ColorLegend::BottomTop, ColorLegend::Left);

  lighting_enabled_ = false;
  disableLighting();
  lights_ = std::vector<Light>(8);
}

/*!
  Release allocated resources
*/

Plot3D::~Plot3D()
{
	makeCurrent();
	SaveGlDeleteLists( displaylists_p[0], displaylists_p.size() );
	datacolor_p->destroy();
  delete userplotstyle_p;
  for (ELIT it = elist_p.begin(); it!=elist_p.end(); ++it)
    delete (*it);

  elist_p.clear();
}


/*!
  Set up the OpenGL rendering state
*/
void Plot3D::initializeGL()
{
  glEnable( GL_BLEND );
  glEnable(GL_DEPTH_TEST);
	glShadeModel(GL_SMOOTH);
	
  // Set up the lights

  disableLighting();
	
  GLfloat whiteAmb[4] = {1.0, 1.0, 1.0, 1.0};
    
  setLightShift(0, 0, 3000);
  glEnable(GL_COLOR_MATERIAL);

	glLightModeli(GL_LIGHT_MODEL_TWO_SIDE, GL_TRUE);
  glLightModelfv(GL_LIGHT_MODEL_AMBIENT, whiteAmb);

  setMaterialComponent(GL_DIFFUSE, 1.0);
  setMaterialComponent(GL_SPECULAR, 0.3);
  setMaterialComponent(GL_SHININESS, 5.0);
  setLightComponent(GL_DIFFUSE, 1.0);
  setLightComponent(GL_SPECULAR, 1.0);

  initializedGL_ = true;	
  if (renderpixmaprequest_)
  {
    updateData();
    renderpixmaprequest_ = false;
  }
}

/*!
  Paint the widgets content.
*/
void Plot3D::paintGL()
{
	glClearColor(bgcolor_.r, bgcolor_.g, bgcolor_.b, bgcolor_.a);
	glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
	
  glMatrixMode( GL_MODELVIEW );
	glPushMatrix();
  applyLights();

  glRotatef( -90, 1.0, 0.0, 0.0 ); 
  glRotatef( 0.0, 0.0, 1.0, 0.0 ); 
  glRotatef( 0.0, 0.0, 0.0, 1.0 );

	title_.setRelPosition(titlerel_, titleanchor_);
	title_.draw();
	// Axis titles drawn later via drawScreenAxisTitles() after OROS color-bar,
	// otherwise the world-positioned legend caption covers / replaces them.
	
	applyDataViewMatrices();
  
  if (lighting_enabled_)
    glEnable(GL_NORMALIZE);

  for (unsigned i=0; i!= displaylists_p.size(); ++i)
	{
		if (i!=LegendObject)
			glCallList( displaylists_p[i] );
	}
  coordinates_p.draw();

  Triple beg = coordinates_p.first();
  Triple end = coordinates_p.second();

  // OROS left wall: thickness == color-bar width; front face is the color bar
  if (beg != end && (orosFaceWall_ || displaylegend_))
  {
    if (displaylegend_ && legend_.colors.empty() && datacolor_p)
      datacolor_p->createVector(legend_.colors);

    const double dx = (end.x - beg.x);
    const double dy = (end.y - beg.y);
    const double span = (end - beg).length();
    // Left color-bar width (data X). Back-wall thickness must match this *on screen*
    // after glScalef(xScale_, yScale_, ...):  Ty * yScale_ == Tx * xScale_
    double Tx = (dx > 0.0) ? (dx * 0.010) : (span * 0.006);
    if (Tx <= 0.0)
      Tx = span * 0.006;
    double Ty = Tx;
    if (xScale_ > 1e-12 && yScale_ > 1e-12)
      Ty = Tx * (xScale_ / yScale_);
    else if (dx > 1e-12 && dy > 0.0)
      Ty = Tx * (dy / dx);
    if (dy > 0.0 && Ty > dy * 0.05)
      Ty = dy * 0.05;

    const double x0 = beg.x - Tx; // outer
    const double x1 = beg.x;      // inner (= left grid plane)
    const double y0 = beg.y;      // front
    const double y1 = end.y;      // back
    const double z0 = beg.z;
    const double z1 = end.z;

    glPushAttrib(GL_ENABLE_BIT | GL_POLYGON_BIT | GL_LINE_BIT | GL_CURRENT_BIT | GL_DEPTH_BUFFER_BIT);
    glDisable(GL_LIGHTING);
    glEnable(GL_BLEND);
    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
    glPolygonMode(GL_FRONT_AND_BACK, GL_FILL);
    glEnable(GL_DEPTH_TEST);

    auto quad = [](double ax, double ay, double az,
                   double bx, double by, double bz,
                   double cx, double cy, double cz,
                   double px, double py, double pz) {
      glBegin(GL_QUADS);
      glVertex3d(ax, ay, az);
      glVertex3d(bx, by, bz);
      glVertex3d(cx, cy, cz);
      glVertex3d(px, py, pz);
      glEnd();
    };

    // Transparent left-wall body (same thickness as color bar), all faces except front
    glColor4d(0.75, 0.78, 0.85, 0.22);
    glDepthMask(GL_FALSE);
    glEnable(GL_POLYGON_OFFSET_FILL);
    glPolygonOffset(1.0f, 1.0f);
    // outer / inner (full depth)
    quad(x0, y0, z0,  x0, y1, z0,  x0, y1, z1,  x0, y0, z1);
    quad(x1, y0, z0,  x1, y0, z1,  x1, y1, z1,  x1, y1, z0);
    // back
    quad(x0, y1, z0,  x0, y1, z1,  x1, y1, z1,  x1, y1, z0);
    // top / bottom
    quad(x0, y0, z1,  x1, y0, z1,  x1, y1, z1,  x0, y1, z1);
    quad(x0, y0, z0,  x0, y1, z0,  x1, y1, z0,  x1, y0, z0);
    glDisable(GL_POLYGON_OFFSET_FILL);
    glDepthMask(GL_TRUE);

    // Front face = color bar (paint gradient), or transparent if no legend colors
    if (displaylegend_ && !legend_.colors.empty())
    {
      const unsigned n = static_cast<unsigned>(legend_.colors.size());
      const double hz = (z1 - z0) / static_cast<double>(n);
      for (unsigned i = 0; i < n; ++i)
      {
        const RGBA& rgb = legend_.colors[i];
        glColor4d(rgb.r, rgb.g, rgb.b, rgb.a);
        const double za = z0 + i * hz;
        const double zb = z0 + (i + 1) * hz;
        quad(x0, y0, za,  x1, y0, za,  x1, y0, zb,  x0, y0, zb);
      }

      // Scale/numbers on the front face (ColorLegend strip = front)
      legend_.setWorldPosition(Triple(x0, y0, z0), Triple(x1, y0, z1));
      legend_.draw();
    }
    else
    {
      glColor4d(0.75, 0.78, 0.85, 0.22);
      glDepthMask(GL_FALSE);
      quad(x0, y0, z0,  x1, y0, z0,  x1, y0, z1,  x0, y0, z1);
      glDepthMask(GL_TRUE);
    }

    // Back wall thickness == left color-bar width (same visual size after axis scale)
    {
      const double xb0 = x0;      // include left-wall outer so L-corner joins
      const double xb1 = end.x;
      const double yb0 = y1;      // inner (= back grid)
      const double yb1 = y1 + Ty; // outer (further back)

      glColor4d(0.75, 0.78, 0.85, 0.22);
      glDepthMask(GL_FALSE);
      glEnable(GL_POLYGON_OFFSET_FILL);
      glPolygonOffset(1.0f, 1.0f);
      // outer / inner faces
      quad(xb0, yb1, z0,  xb1, yb1, z0,  xb1, yb1, z1,  xb0, yb1, z1);
      quad(xb0, yb0, z0,  xb0, yb0, z1,  xb1, yb0, z1,  xb1, yb0, z0);
      // left / right ends
      quad(xb0, yb0, z0,  xb0, yb1, z0,  xb0, yb1, z1,  xb0, yb0, z1);
      quad(xb1, yb0, z0,  xb1, yb0, z1,  xb1, yb1, z1,  xb1, yb1, z0);
      // top / bottom
      quad(xb0, yb0, z1,  xb1, yb0, z1,  xb1, yb1, z1,  xb0, yb1, z1);
      quad(xb0, yb0, z0,  xb0, yb1, z0,  xb1, yb1, z0,  xb1, yb0, z0);
      glDisable(GL_POLYGON_OFFSET_FILL);
      glDepthMask(GL_TRUE);
    }

    glPopAttrib();
  }

  if (overlayDrawable_)
    overlayDrawable_->draw();
	
  if (lighting_enabled_)
    glDisable(GL_NORMALIZE);
  
  glMatrixMode( GL_MODELVIEW );
  glPopMatrix();

  // Screen-fixed axis titles on top of 3D / OROS color-bar (must not use world legend caption)
  drawScreenAxisTitles();
}

void Plot3D::applyDataViewMatrices()
{
	Triple beg = coordinates_p.first();
	Triple end = coordinates_p.second();
	Triple center = beg + (end - beg) / 2;
	double radius = (center - beg).length();

	glMatrixMode(GL_MODELVIEW);
	glLoadIdentity();

	if (orosFaceWall_)
	{
		const double th = orosDepthSkew_ * 3.14159265358979323846 / 180.0;
		const double shx = std::sin(th);
		const double shy = orosFloorOpen_;
		const double wallH = orosWallHeight_;
		const GLdouble shear[16] = {
			1.0, 0.0, 0.0, 0.0,
			shx, 1.0, shy, 0.0,
			0.0, 0.0, wallH, 0.0,
			0.0, 0.0, 0.0, 1.0
		};
		glRotatef(-90.0, 1.0, 0.0, 0.0);
		glMultMatrixd(shear);
	}
	else
	{
		glRotatef(xRot_ - 90, 1.0, 0.0, 0.0);
		glRotatef(yRot_, 0.0, 1.0, 0.0);
		glRotatef(zRot_, 0.0, 0.0, 1.0);
	}

	glScalef(zoom_ * xScale_, zoom_ * yScale_, zoom_ * zScale_);
	glTranslatef(xShift_ - center.x, yShift_ - center.y, zShift_ - center.z);

	glMatrixMode(GL_PROJECTION);
	glLoadIdentity();

	if (beg != end)
	{
		if (orosFaceWall_)
			glFrustum(-radius, +radius, -radius, +radius, 3 * radius, 400 * radius);
		else if (ortho_)
			glOrtho(-radius, +radius, -radius, +radius, 0, 40 * radius);
		else
			glFrustum(-radius, +radius, -radius, +radius, 5 * radius, 400 * radius);
	}
	else
	{
		if (orosFaceWall_)
			glFrustum(-1.0, 1.0, -1.0, 1.0, 6.0, 100.0);
		else if (ortho_)
			glOrtho(-1.0, 1.0, -1.0, 1.0, 10.0, 100.0);
		else
			glFrustum(-1.0, 1.0, -1.0, 1.0, 10.0, 100.0);
	}

	// Same as original paintGL: VP shift is applied on the projection matrix
	const double eyeZ = orosFaceWall_ ? (-4.5 * radius) : (-7.0 * radius);
	glTranslatef(xVPShift_ * 2 * radius, yVPShift_ * 2 * radius, eyeZ);
	glMatrixMode(GL_MODELVIEW);
}

bool Plot3D::mapWorldToWidget(const Triple& world, QPointF& widgetPos)
{
	makeCurrent();
	glMatrixMode(GL_MODELVIEW);
	glPushMatrix();
	glMatrixMode(GL_PROJECTION);
	glPushMatrix();

	applyDataViewMatrices();

	GLdouble winx = 0.0, winy = 0.0, winz = 0.0;
	const bool ok = World2ViewPort(winx, winy, winz, world.x, world.y, world.z);

	glMatrixMode(GL_PROJECTION);
	glPopMatrix();
	glMatrixMode(GL_MODELVIEW);
	glPopMatrix();

	if (!ok) {
		return false;
	}
	// GL viewport origin is bottom-left; Qt widget origin is top-left
	widgetPos = QPointF(winx, height() - 1.0 - winy);
	return true;
}


/*!
  Set up the OpenGL view port
*/
void Plot3D::resizeGL( int w, int h )
{
	glViewport( 0, 0, w, h );
	paintGL();
}

/*!
  Reimplemented from QGLWidget
*/
QPixmap Plot3D::renderPixmap(int w/* =0 */, int h/* =0 */, bool useContext/* =false */)
{
  renderpixmaprequest_ = true;
  return QGLWidget::renderPixmap(w,h,useContext);
}

/*!
	Create a coordinate system with generating corners beg and end 
*/
void Plot3D::createCoordinateSystem( Triple beg, Triple end )
{
	if (beg != coordinates_p.first() || end != coordinates_p.second())
		coordinates_p.init(beg, end);
}

/*!
	Create a coordinate system from data
*/
void Plot3D::createCoordinateSystem()
{
	calculateHull();
  Triple beg = hull().minVertex; // Irix 6.5 compiler bug
  Triple end = hull().maxVertex;
  createCoordinateSystem(beg, end);
}

/*!
  Show a color legend
*/
void Plot3D::showColorLegend( bool show )
{
 	displaylegend_ = show;
	if (show)
    datacolor_p->createVector(legend_.colors);
	updateGL();
}

void Plot3D::setMeshColor(RGBA rgba)
{
	meshcolor_ = rgba;
}

void Plot3D::setBackgroundColor(RGBA rgba)
{
	bgcolor_ = rgba;
}


/*!
	assign a new coloring object for the data.
*/
void Plot3D::setDataColor( Color* col )
{
	Q_ASSERT(datacolor_p);

	datacolor_p->destroy();
	datacolor_p = col;
	// Keep legend in sync with data colormap (from app settings / gradient)
	if (displaylegend_ && datacolor_p)
		datacolor_p->createVector(legend_.colors);
}

/*!
  Set up ortogonal or perspective mode and updates widget
*/
void Plot3D::setOrtho( bool val )
{
	if (val == ortho_)
		return;
	ortho_ = val;
	updateGL();
	
	emit projectionChanged(val);
}

void Plot3D::setOrosFaceWall(bool on)
{
	if (orosFaceWall_ == on)
		return;
	orosFaceWall_ = on;
	updateGL();
}

namespace
{
	double clampOrosDepthSkew(double deg)
	{
		if (deg < -80.0) deg = -80.0;
		if (deg >  80.0) deg =  80.0;
		return deg;
	}

	double clampOrosFloorOpen(double open)
	{
		if (open < 0.05) open = 0.05;
		if (open > 2.8) open = 2.8;
		return open;
	}

	double clampOrosWallHeight(double h)
	{
		if (h < 0.04) h = 0.04;
		if (h > 2.8) h = 2.8;
		return h;
	}
}

void Plot3D::setOrosDepthSkew(double deg)
{
	setOrosView(deg, orosFloorOpen_, orosWallHeight_);
}

void Plot3D::setOrosFloorOpen(double open)
{
	setOrosView(orosDepthSkew_, open, orosWallHeight_);
}

void Plot3D::setOrosWallHeight(double h)
{
	setOrosView(orosDepthSkew_, orosFloorOpen_, h);
}

void Plot3D::setOrosView(double skewDeg, double floorOpen, double wallHeight)
{
	const double skew = clampOrosDepthSkew(skewDeg);
	const double open = clampOrosFloorOpen(floorOpen);
	const double wall = clampOrosWallHeight(wallHeight);

	if (orosDepthSkew_ == skew && orosFloorOpen_ == open && orosWallHeight_ == wall)
		return;

	orosDepthSkew_ = skew;
	orosFloorOpen_ = open;
	orosWallHeight_ = wall;
	updateGL();
}

/*!
  Set style of coordinate system
*/
void Plot3D::setCoordinateStyle(COORDSTYLE st)
{
	coordinates_p.setStyle(st);
	updateGL();
}

/*!
  Set plotstyle for the standard plotting types. An argument of value Qwt3D::USER
  is ignored.
*/
void Plot3D::setPlotStyle( PLOTSTYLE val )
{
  if (val == Qwt3D::USER)
    return;
  delete userplotstyle_p;
  userplotstyle_p = 0;
  plotstyle_ = val;
}

/*!
  Set plotstyle to Qwt3D::USER and an associated enrichment object.
*/
Qwt3D::Enrichment* Plot3D::setPlotStyle( Qwt3D::Enrichment const& obj )
{
  if (&obj == userplotstyle_p)
    return userplotstyle_p;
  
  delete userplotstyle_p;
  userplotstyle_p = obj.clone();
  plotstyle_ = Qwt3D::USER;
  return userplotstyle_p;
}

/*!
  Set shading style
*/
void Plot3D::setShading( SHADINGSTYLE val )
{
	if (val == shading_)
		return;
	
	shading_ = val;
	
	switch (shading_)
	{
		case FLAT:
			glShadeModel(GL_FLAT);
			break;
		case GOURAUD:
			glShadeModel(GL_SMOOTH);
			break;
		default:
			break;
	}
	updateGL();
}

/*!
  Set number of isolines. The lines are equidistant between minimal and maximal Z value
*/
void Plot3D::setIsolines(int steps)
{
	if (steps < 0)
		return;

	isolines_ = steps;
}

/*!
  Set Polygon offset. The function affects the OpenGL rendering process. 
	Try different values for surfaces with polygons only and with mesh and polygons
*/
void Plot3D::setPolygonOffset( double val )
{
	polygonOffset_ = val;
}

void Plot3D::setMeshLineWidth( double val )
{
	Q_ASSERT(val>=0);

	if (val < 0)
		return;
	
	meshLineWidth_ = val;
}


/*!
Set relative caption position (0.5,0.5) means, the anchor point lies in the center of the screen
*/
void Plot3D::setTitlePosition(double rely, double relx, Qwt3D::ANCHOR anchor)
{
	titlerel_.y = (rely<0 || rely>1) ? 0.5 : rely;
	titlerel_.x = (relx<0 || relx>1) ? 0.5 : relx;

	titleanchor_ = anchor;
}

/*!
Set caption font
*/
void Plot3D::setTitleFont(const QString& family, int pointSize, int weight, bool italic)
{ 
	title_.setFont(family, pointSize, weight, italic);
}

void Plot3D::setScreenAxisTitles(const QString& left, const QString& bottom, const QString& right)
{
	axisTitleLeft_.setString(left);
	axisTitleBottom_.setString(bottom);
	axisTitleRight_.setString(right);
	updateGL();
}

void Plot3D::setScreenAxisTitleFont(const QString& family, int pointSize, int weight, bool italic)
{
	axisTitleLeft_.setFont(family, pointSize, weight, italic);
	axisTitleBottom_.setFont(family, pointSize, weight, italic);
	axisTitleRight_.setFont(family, pointSize, weight, italic);
}

void Plot3D::setScreenAxisTitleColor(Qwt3D::RGBA col)
{
	axisTitleLeft_.setColor(col);
	axisTitleBottom_.setColor(col);
	axisTitleRight_.setColor(col);
}

void Plot3D::drawScreenAxisTitles()
{
	GLint vp[4];
	glGetIntegerv(GL_VIEWPORT, vp);

	glMatrixMode(GL_PROJECTION);
	glPushMatrix();
	glLoadIdentity();
	glOrtho(vp[0], vp[0] + vp[2], vp[1], vp[1] + vp[3], -1.0, 1.0);

	glMatrixMode(GL_MODELVIEW);
	glPushMatrix();
	glLoadIdentity();

	glDisable(GL_DEPTH_TEST);
	axisTitleLeft_.setAngle(-90.0);
	axisTitleLeft_.setRelPosition(Tuple(0.04, 0.52), CenterLeft);
	axisTitleLeft_.draw();
	axisTitleBottom_.setAngle(0.0);
	axisTitleBottom_.setRelPosition(Tuple(0.50, 0.06), BottomCenter);
	axisTitleBottom_.draw();
	axisTitleRight_.setAngle(90.0);
	axisTitleRight_.setRelPosition(Tuple(0.96, 0.52), CenterRight);
	axisTitleRight_.draw();
	glEnable(GL_DEPTH_TEST);

	glMatrixMode(GL_MODELVIEW);
	glPopMatrix();
	glMatrixMode(GL_PROJECTION);
	glPopMatrix();
	glMatrixMode(GL_MODELVIEW);
}

Enrichment* Plot3D::addEnrichment(Enrichment const& e)
{
  if ( elist_p.end() == std::find( elist_p.begin(), elist_p.end(), &e ) )
    elist_p.push_back(e.clone());
  return elist_p.back();
}

bool Plot3D::degrade(Enrichment* e)
{
	ELIT it = std::find(elist_p.begin(), elist_p.end(), e);
	
	if ( it != elist_p.end() )
	{
		delete (*it);
    elist_p.erase(it);
    return true;
	}
  return false;
}

void Plot3D::createEnrichments()
{
  for (ELIT it = elist_p.begin(); it!=elist_p.end(); ++it)
  {
    this->createEnrichment(**it);
  } 
}

/*!
  Update OpenGL data representation
*/
void Plot3D::updateData()
{
	makeCurrent();
  GLStateBewarer dt(GL_DEPTH_TEST, true);
	GLStateBewarer ls(GL_LINE_SMOOTH, true);

	calculateHull();	

	SaveGlDeleteLists(displaylists_p[DataObject], 1); // nur Daten
	
	displaylists_p[DataObject] = glGenLists(1);
	glNewList(displaylists_p[DataObject], GL_COMPILE);
	
  this->createEnrichments();
	this->createData();
		
	glEndList();
}
