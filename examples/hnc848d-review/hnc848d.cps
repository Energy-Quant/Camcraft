// IRONMAC IMU-5X-400 PRO. Independent offline CamCraft example; requires the explicit RTCP/stroke host.
// HCNC HNC-8 V2.42, 15.2-15.3; CamCraft cl/pose.rs (angles_to_axis).
// Offline review ONLY: every output line is a comment, including program markers.
description = "IRONMAC IMU-5X-400 PRO | HNC-848-D | OFFLINE REVIEW";
vendor = "Camcraft";
legal = "Local engineering review. Not approved for machine operation.";
certificationLevel = 0;
extension = "txt";
capabilities = 1;
serves = "mill";
programUnits = "mm";
workOffsetIndex = true;
workOffsetMax = 6;
coolantModes = true;
failOnWarning = true;
lineEnding = "crlf";

var selected = 0, current = null, last = null, failed = false, finished = 0;
var rad = Math.PI / 180;
var spans = {}, strokes = [];
var reviewTool = null;
function workOffsetName(n) { return "G" + (53 + n); }
function range(t) { return Array.isArray(t) && t.length === 2 && finite(t[0]) && finite(t[1]) && t[0] < t[1]; }

function stop(reason) {
    failed = true;
    message("IMU PREVIEW: " + reason);
}
function line(s) {
    if (!failed) writeln(";@ " + s);
}
function finite(v) {
    return typeof v === "number" && isFinite(v);
}
function between(v, lo, hi) {
    return finite(v) && v >= lo && v <= hi;
}
function integer(v, lo, hi) {
    return between(v, lo, hi) && v === Math.floor(v);
}
function onOpen() {
    if (typeof __acSweep !== "function") return stop("review fork with __acSweep required");
    var r = machine.rotaries;
    if (machine.controllerRtcp !== true || machine.rtcp !== true) {
        return stop("explicit controller.rtcp=true and a tilting table required; use the review fork");
    }
    if (machine.model !== "IRONMAC IMU-5X-400 PRO / HNC-848-D [PREVIEW]" ||
        machine.units !== "mm" ||
        (postOptions.Units && postOptions.Units !== "mm") ||
        !r || r.length !== 2 || r[0].name !== "A" || r[1].name !== "C" ||
        !r[0].turnsPart || !r[1].turnsPart || r[1].parent !== "A" ||
        String(r[0].direction) !== "1,0,0" || String(r[1].direction) !== "0,0,1" ||
        String(r[0].pivot) !== "0,0,80" || String(r[1].offset) !== "0,0,-80" ||
        r[0].zeroOffset || r[1].zeroOffset ||
        r[0].signConvention !== "tool_rh" || r[1].signConvention !== "tool_rh" ||
        r[0].parent != null || r[0].offset != null || r[1].pivot != null ||
        r[0].rollover === true || !range(r[0].travel) ||
        !integer(program.number, 1, 99999)) {
        return stop("expected the metric IRONMAC A/C RTCP profile and numeric program id");
    }
    if (r[1].travel != null ? !range(r[1].travel) : r[1].rollover !== true) {
        return stop("C travel must be stated unless rollover is explicit");
    }
    for (var i=0; i<3; i++) {
        var key = "XYZ"[i], length = machine.stroke && machine.stroke[key];
        if (!finite(length) || length <= 0 || !machine.travel || !range(machine.travel[key])) {
            return stop(key+" stroke and travel required");
        }
        strokes[i] = Math.min(length, [450,440,450][i]);
    }
    line("OFFLINE REVIEW ONLY / NOT NC / NO VERIFIED PLC, APPROACH OR PARK");
    line("%" + program.number);
    line("G21 G17 G40 G80 G90 G94");
}
function onToolChange(t) {
    if (current || !integer(t, 1, 20)) return stop("invalid tool or change inside a section");
    selected = t;
}
function onSpindleSpeed() {
    if (current && properties.SpindleSpeed !== current.rpm) stop("in-section spindle change");
}
function onSection() {
    var p = properties, flood = !p.Coolant || p.Coolant === "flood";
    if (current || !selected || p.ToolNumber !== selected ||
        !integer(p.SpindleSpeed, 1, Math.min(machine.spindleMax, 20000)) ||
        !between(p.ToolDiameter, 0.001, 60) || !integer(p.WorkOffset, 1, 6) ||
        !finite(p.OriginX) || !finite(p.OriginY) || !finite(p.OriginZ) ||
        (p.SpindleDirection && p.SpindleDirection !== "cw") ||
        (!flood && p.Coolant !== "off") || p.LiveTool || p.FeedReference ||
        p.TrunnionAPivot || p.TrunnionWcsOffset || p.TrunnionWorkDatum) {
        return stop("invalid/missing T, S, diameter, WCS, origin or unsupported mode");
    }
    // With no measured lengths we cannot combine two tools' gauge-line travel.
    if (reviewTool && (selected !== reviewTool.number || p.ToolDiameter !== reviewTool.diameter)) {
        return stop("one tool per review; tool length change is not modeled");
    }
    reviewTool = {number:selected, diameter:p.ToolDiameter};
    if (flood && !machine.coolants.some(function(c) {
        return c.name === "Flood" && c.mCode === "M8";
    })) return stop("flood code not confirmed in machine");
    // A new operation on the same work offset does not reset the slides.
    var w = p.WorkOffset;
    if (!spans[w]) spans[w] = {program:[], table:[]};
    current = {origin:[p.OriginX,p.OriginY,p.OriginZ], w:w,
               rpm:p.SpindleSpeed, flood:flood, count:0, span:spans[w]};
    line("SETUP CHECK REQUIRED: CLEARANCE / ATC / CLAMPS / H REGISTER");
    line("T" + selected + " M6");
    line(workOffsetName(current.w));
    line("S" + current.rpm + " M3");
    if (flood) line("M8");
    line("G43.4 H" + selected);
}

// Tool direction in work coordinates: Rz(c) Ry(b) Rx(a) Z.
// Invert the two table rotations, not the tip position (the control owns RTCP).
function pose(p) {
    if (p.A === undefined && p.B === undefined && p.C === undefined) return current && current.count ? last : [0,0];
    if (!finite(p.A) || !finite(p.B) || !finite(p.C)) return null;
    if (p.B === 0) return [p.A,p.C]; // preserve explicit winding, even at A=0
    var a = p.A*rad, b = p.B*rad, c = p.C*rad;
    var x = Math.cos(a)*Math.sin(b), y = -Math.sin(a), z = Math.cos(a)*Math.cos(b);
    var mag = Math.sqrt(x*x + y*y), tilt = Math.atan2(mag,z)/rad;
    var ref = last ? last[1] : 0;
    if (mag < 1e-10) return z > 0 ? [0,ref] : null;
    var az = Math.atan2(x,-y)/rad + c/rad;
    var c1 = az + 360*Math.round((ref-az)/360);
    var c2 = c1 + (c1 > ref ? -180 : 180);
    var prev = last ? last[0] : 0;
    return Math.abs(prev-tilt)+Math.abs(c1-ref) <= Math.abs(prev+tilt)+Math.abs(c2-ref)
        ? [tilt,c1] : [-tilt,c2];
}
// Screen endpoints in the demo setup only. C turns first about local -Z,
// then A about -X through the stated pivot. A constant tool length cancels
// in a span. These coordinates must NEVER replace the RTCP tip words.
function tableTip(xyz, ac) {
    var a = -ac[0]*rad, c = -ac[1]*rad, h = machine.rotaries[0].pivot[2];
    var x = xyz[0]*Math.cos(c)-xyz[1]*Math.sin(c);
    var y = xyz[0]*Math.sin(c)+xyz[1]*Math.cos(c), z = xyz[2]-h;
    return [x, y*Math.cos(a)-z*Math.sin(a), h+y*Math.sin(a)+z*Math.cos(a)];
}
function fits(span, i, value) {
    if (!finite(value)) return false;
    if (!span[i]) span[i] = [value, value];
    var b = span[i];
    b[0] = Math.min(b[0], value);
    b[1] = Math.max(b[1], value);
    return b[1]-b[0] <= strokes[i]+1e-8;
}
function move(rapid) {
    if (failed) return;
    var p = properties, s = current, ac = pose(p);
    if (!s || !ac || p.WorkOffset !== s.w || p.SpindleSpeed !== s.rpm ||
        p.OriginX !== s.origin[0] || p.OriginY !== s.origin[1] || p.OriginZ !== s.origin[2] ||
        p.ToolNumber !== selected || p.InverseTimeFeed != null || p.FeedReference ||
        !finite(p.X) || !finite(p.Y) || !finite(p.Z)) return stop("incomplete point or changed section");
    var t = machine.rotaries[0].travel, ct = machine.rotaries[1].travel;
    var aWord = formatUnit(ac[0],5), cWord = formatUnit(ac[1],5);
    var joints = [Number(aWord), Number(cWord)];
    if (!between(ac[0],Math.max(-120,t[0]),Math.min(120,t[1])) ||
        !between(joints[0],t[0],t[1])) return stop("A travel");
    if (!between(ac[1],-360000,360000) || !finite(joints[1]) ||
        (ct && (!between(ac[1],ct[0],ct[1]) || !between(joints[1],ct[0],ct[1])))) {
        return stop("C travel or preview winding limit");
    }
    if (last && (Math.abs(last[1]-joints[1]) >= 180 || Math.abs(last[0]-joints[0]) >= 180)) {
        return stop("ambiguous rotary unwind; split and review");
    }
    if (!s.count && !rapid) return stop("first point must be a positioning record");
    if (!rapid && !between(p.FeedRate,0.001,Math.min(machine.feedRateMax,32000))) return stop("feed");
    var xyz = [p.X-s.origin[0],p.Y-s.origin[1],p.Z-s.origin[2]];
    var text = rapid ? "G00" : "G01";
    var tip = [];
    for (var i=0; i<3; i++) {
        var key = "XYZ"[i], bounds = machine.travel[key], v = xyz[i];
        var word = formatUnit(v,3);
        tip[i] = Number(word);
        if (!between(v,bounds[0],bounds[1]) || !between(tip[i],bounds[0],bounds[1]) ||
            !fits(s.span.program,i,v) || !fits(s.span.program,i,tip[i])) return stop(key+" program span");
        text += " "+key+word;
    }
    var table = tableTip(tip,joints);
    for (var j=0; j<3; j++) {
        if (!fits(s.span.table,j,table[j])) return stop("XYZ"[j]+" RTCP span exceeds slide stroke");
    }
    var next = tip.concat(joints);
    if (s.previous) {
        // Synchronized linear XYZAC model only, not proof of a controller rapid.
        var box = JSON.parse(String(__acSweep(JSON.stringify([s.previous,next,machine.rotaries[0].pivot[2]]))));
        if (!box) return stop("unresolved RTCP sweep; subdivide and review");
        for (var k=0; k<3; k++) {
            if (!fits(s.span.table,k,box[0][k]) || !fits(s.span.table,k,box[1][k])) {
                var extent = s.span.table[k];
                return stop("XYZ"[k]+" RTCP span: upper bound "+formatUnit(extent[1]-extent[0],6)+
                    " mm exceeds stroke "+formatUnit(strokes[k],6)+" mm between moves "+s.count+" and "+(s.count+1));
            }
        }
    }
    s.previous = next;
    text += " A"+aWord+" C"+cWord;
    if (!rapid) text += " F"+formatUnit(p.FeedRate,3);
    line(text);
    last = joints;
    s.count++;
}
function onRapid() { move(true); }
function onLinear() { move(false); }
function onPlunge() { move(false); }
function onCircular() { stop("linearize arcs upstream for RTCP"); }
function onCycle() { stop("expand canned cycles upstream; tapping not supported"); }
function onRadiusCompensation() { stop("use cutter centre paths only"); }
function onProbe() { stop("probing not supported"); }
function onThreadCycle() { stop("thread cycle not supported"); }
function onPartTransfer() { stop("part transfer not supported"); }
function onComment() { stop("unresolved CamCraft warning"); }
function onSectionEnd() {
    if (failed) return;
    if (!current || !current.count) return stop("empty section");
    if (current.flood) line("M9");
    line("M5");
    line("CHECK REQUIRED: RETRACT / RTCP CANCELLATION / SAFE ROTARY RETURN");
    line("G49");
    current = null;
    finished++;
}
function onClose() {
    if (failed) return;
    if (current || !finished) return stop("incomplete program");
    line("M30");
}
