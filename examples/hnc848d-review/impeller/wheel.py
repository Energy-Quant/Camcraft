"""Synthetic AC fixture, not a machine program. Original parametric wheel;
ball offsets per Patrikalakis/Maekawa/Cho, MIT Hyperbook 11.3.1 (11.17).
All lengths are mm. Coordinates describe the ball's axial tip, not its centre.
"""
from math import atan, asin, cos, degrees, hypot, pi, radians, sin, sqrt


def floor(u):
    return 22 + 22*(1-u)**3


def height(u):
    return 12 + 22*(1-u)**2


def angle(u, v, sign):
    r = 25+63*u
    return radians(-22*u-43*u*u-(16-10*u)*v) + sign*(2.1-.8*u)*(1-.3*v)/r


def polar(r, t, z):
    return r*cos(t), r*sin(t), z


def axis(a, c):
    a, c = radians(a), radians(c)
    return sin(a)*sin(c), -sin(a)*cos(c), cos(a)


def flank(u, v, blade, side):
    r = 25+63*u
    t = angle(u, v, side) - blade*2*pi/9
    # Orthogonality to both partial derivatives in the radial/azimuth/Z basis.
    tu = r*radians(-22-86*u+10*v) - side*(.8+63*(2.1-.8*u)/r)*(1-.3*v)
    tv = -r*radians(16-10*u) - side*.3*(2.1-.8*u)
    zu = -66*(1-u)**2-44*v*(1-u)
    nz = -tv/height(u)
    nr = -(tu+nz*zu)/63
    scale = side*3.12/hypot(nr, 1, nz)
    if side > 0:
        a, c = -12-14*sin(pi*u)-5*u, degrees(t)-24-31*u
    else:
        a, c = degrees(atan(nz+.16)), degrees(t)-12*u
    dx, dy, dz = axis(a, c)
    nx, ny = nr*cos(t)-sin(t), nr*sin(t)+cos(t)
    if scale*(nx*dx+ny*dy+nz*dz) <= 0:
        raise ValueError('Requested contact is on the non-cutting side')
    x, y, z = polar(r, t, floor(u)+v*height(u))
    return x+scale*nx-3*dx, y+scale*ny-3*dy, z+scale*nz-3*dz, a, c


# Meridional profile of the hub, excluding its through bore.
HUB = [(8, 69), (9, 70), (13, 70), (14, 69), (16, 62), (19, 54),
       (22, 48), (25, 44)]


def envelope(r, crown):
    """Upright ball-tip Z over a surface of revolution, before leaving stock."""
    def profile(q):
        if q < 25:
            for (x, z), (y, w) in zip(HUB, HUB[1:]):
                if x <= q <= y:
                    return z+(q-x)*(w-z)/(y-x)
            return 14
        u = min(1, (q-25)/63)
        return floor(u) + (height(u) if crown and q <= 88 else 0)

    return max(profile(r+i/20)+sqrt(max(0, 9-(i/20)**2))-3 for i in range(-60, 61))


def opening(r):
    """Angle window for an upright rougher, projecting both neighbouring blades.

    Inflate the cutter disc for rough allowance and angular chord error. The
    simulator does not consume this window or protect the nominal geometry.
    """
    lo, hi = -pi, pi
    for j in range(-38, 39):
        q = r+j/10
        if 25 <= q <= 88:
            u = (q-25)/63
            margin = 2*asin(sqrt(max(0, 3.8**2-(r-q)**2)/(4*r*q)))
            lo = max(lo, angle(u, 0, 1)+margin)
            hi = min(hi, angle(u, 1, -1)+2*pi/9-margin)
    return lo, hi


def raised(p):
    x, y, z, a, c = p
    dx, dy, dz = axis(a, c)
    return x+(104-z)*dx/dz, y+(104-z)*dy/dz, 104, a, c


def routes():
    # Profile the top of the blank, leaving a small skin above the crowns.
    for layer in (68, 56, 44, 0):
        for i in range(37):
            r = 90-i*2.25
            z = max(layer, envelope(r, True)+.55)
            if layer and z != layer:
                continue
            n = max(32, round(2*pi*r/4))
            yield 'face', -1, [(*polar(r, 2*pi*j/n, z), 0, 0) for j in range(n+1)]

    # Open the central bore in steps. Retain a floor skin over the backing.
    for z in range(68, 19, -8):
        bore = [(0, 0, z, 0, 0)]
        for r in (2, 4.8):
            bore.extend((*polar(r, 2*pi*j/32, z), 0, 0) for j in range(33))
        yield 'face', -1, bore

    # Four successive depths, zig-zag across the channel in radial strips.
    strips = []
    for i in range(31):
        r = 91-i*2.1
        lo, hi = opening(r)
        if hi > lo:
            strips.append((r, lo, hi, envelope(r, True)+.55, envelope(r, False)+.65))
    for b in range(9):
        for depth in range(1, 5):
            path = []
            for i, (r, lo, hi, top, bottom) in enumerate(strips):
                n = max(1, round(r*(hi-lo)/3))
                z = top+(bottom-top)*depth/4
                for j in range(n+1):
                    t = lo+(hi-lo)*(j/n if i % 2 == 0 else 1-j/n)
                    path.append((*polar(r, t-b*2*pi/9, z), 0, -40*b))
            yield 'rough', b, path

    # Finish the twisted flanks in opposite directions, linking on the surface.
    for b in reversed(range(9)):
        for side, tag in [(1, 'plus'), (-1, 'minus')]:
            path = []
            for lane in range(13):
                for j in range(51):
                    u = .018+.974*(j/50 if lane % 2 == 0 else 1-j/50)
                    root = 4.6+4.5*(1-u)**2 if side < 0 else 3.7
                    v = .98-(.98-root/height(u))*lane/12
                    path.append(flank(u, v, b, side))
            yield tag, b, path
