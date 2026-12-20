//! RD binary layout. Based on the protocol in MeerK40t RDJob (MIT).
//! See `docs/RUIDA.ru.md` for the pinned source and license.

use super::{Bounds, Layer, Point};

pub(super) fn swizzle(b: u8) -> u8 {
    // Exchange bit 0 and bit 7, xor the model key, increment modulo 256.
    (((b & 0x7e) | ((b & 1) << 7) | (b >> 7)) ^ 0x88).wrapping_add(1)
}

struct Writer(Vec<u8>);

impl Writer {
    fn cmd(&mut self, op: &[u8]) {
        self.0.extend_from_slice(op);
    }

    fn word(&mut self, v: u32) {
        // Five big-endian 7-bit groups: data bytes never look like opcodes.
        for shift in [28, 21, 14, 7, 0] {
            self.0.push(((v >> shift) & 0x7f) as u8);
        }
    }

    fn scalar(&mut self, op: &[u8], v: u32) {
        self.cmd(op);
        self.word(v);
    }

    fn power(&mut self, op: &[u8], v: u16) {
        self.cmd(op);
        self.cmd(&[(v >> 7) as u8, (v & 0x7f) as u8]);
    }

    fn xy(&mut self, op: &[u8], p: Point) {
        self.cmd(op);
        self.word(p[0]);
        self.word(p[1]);
    }

    fn single_tile(&mut self, sub: u8) {
        // 1 column, 1 row and no displacement. Passes are in the motion
        // stream, not controller repetitions or multi-panel arrays.
        self.cmd(&[0xe7, sub, 0, 1, 0, 1]);
        self.word(0);
        self.word(0);
    }

    fn header(&mut self, work: Bounds, layers: &[Layer]) {
        self.cmd(&[0xd8, 0x10]); // Reference 2: machine zero, NOT current position
        self.cmd(&[0xe6, 0x01, 0xf0]); // Set Absolute; reference point set
        self.cmd(&[0xf1, 0x02, 0]); // disable block cutting
        self.cmd(&[0xd8, 0x00]); // Start Process inside the FILE, never over UDP
        self.xy(&[0xe7, 0x06], [0, 0]); // feed repeat
        self.cmd(&[0xe7, 0x38, 0]); // feed auto-pause off
        self.xy(&[0xe7, 0x03], work.min); // process top left
        self.xy(&[0xe7, 0x07], work.max); // process bottom right
        self.xy(&[0xe7, 0x50], work.min); // document min/max
        self.xy(&[0xe7, 0x51], work.max);
        self.single_tile(0x04);
        self.cmd(&[0xe7, 0x05, 0]); // array direction
        for (i, layer) in layers.iter().enumerate() {
            let p = i as u8;
            self.scalar(&[0xc9, 0x04, p], layer.speed_um_s);
            self.power(&[0xc6, 0x31, p], layer.power);
            self.power(&[0xc6, 0x32, p], layer.power);
            self.power(&[0xc6, 0x41, p], 0); // tube 2 off, including previews
            self.power(&[0xc6, 0x42, p], 0);
            // Part number controls order; BGR color is display metadata only.
            let color = (0x4060c0 + 0x553311 * u32::from(p)) & 0xff_ffff;
            self.scalar(&[0xca, 0x06, p], color);
            self.cmd(&[0xca, 0x41, p, 0]); // vector work mode
            self.xy(&[0xe7, 0x52, p], layer.bounds.min);
            self.xy(&[0xe7, 0x53, p], layer.bounds.max);
            self.xy(&[0xe7, 0x61, p], layer.bounds.min);
            self.xy(&[0xe7, 0x62, p], layer.bounds.max);
        }
        self.cmd(&[0xca, 0x22, (layers.len() - 1) as u8]); // LAST part index
        for sub in [0x54, 0x55] {
            for axis in 0..2 {
                self.scalar(&[0xe7, sub, axis], 0); // pen/layer offsets
            }
        }
        self.xy(&[0xf1, 0x03], [0, 0]); // display offset
        self.scalar(&[0xe7, 0x0a], 0); // no feed
        self.cmd(&[0xea, 0]); // array 0
        self.cmd(&[0xe7, 0x60, 0]); // current element index
        self.cmd(&[0xe7, 0x0b, 0]); // no mirror cut
        self.xy(&[0xe7, 0x13], work.min);
        self.xy(&[0xe7, 0x17], work.max);
        self.xy(&[0xe7, 0x23], [0, 0]); // no array offset
        self.cmd(&[0xe7, 0x24, 0]); // no mirroring
        self.single_tile(0x08);
    }

    fn layer(&mut self, p: u8, layer: &Layer) {
        self.cmd(&[0xca, 0x02, p]); // select part
        self.cmd(&[0xca, 0x01, 0x10]); // first laser device
        self.scalar(&[0xc9, 0x02], layer.speed_um_s);
        self.scalar(&[0xc6, 0x12], 0); // no laser on delay
        self.scalar(&[0xc6, 0x13], 0); // no laser off delay
        self.power(&[0xc6, 0x01], layer.power); // tube 1: min = max
        self.power(&[0xc6, 0x02], layer.power);
        self.power(&[0xc6, 0x21], 0); // tube 2: no power
        self.power(&[0xc6, 0x22], 0);
        self.cmd(&[0xca, 0x03, 1]); // enable tube 1
        for stroke in &layer.strokes {
            self.xy(&[0x88], stroke[0]); // always position laser OFF
            for &point in &stroke[1..] {
                self.xy(&[0xa8], point); // absolute marking segment
            }
        }
        self.cmd(&[0xe7, 0x00]); // end block
        self.cmd(&[0xca, 0x01, 0x00]); // end layer
        self.cmd(&[0xca, 0x01, 0x30]); // disable second-laser offset
    }
}

pub(super) fn file(work: Bounds, layers: &[Layer]) -> Vec<u8> {
    let mut w = Writer(Vec::new());
    w.header(work, layers);
    for (i, layer) in layers.iter().enumerate() {
        w.layer(i as u8, layer);
    }
    // RDJob.write_tail: sum of plain command bytes including EOF, excluding
    // E5 05 and its operand. Bounded by MAX_STROKE_POINTS * 11 * 255 + headers.
    let sum = 0xd7 + w.0.iter().map(|&v| u32::from(v)).sum::<u32>();
    w.scalar(&[0xe5, 0x05], sum);
    w.cmd(&[0xd7]);
    for b in &mut w.0 {
        *b = swizzle(*b);
    }
    w.0
}
