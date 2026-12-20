//! Three-axis planar drafts from the CamCraft workbench brief and its independent cut segments.
use crate::surfaces::{Part, Passes};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Strategy {
    #[default]
    Parallel,
    Alternate,
    Cross,
}

impl Strategy {
    pub const ALL: [Self; 3] = [Self::Parallel, Self::Alternate, Self::Cross];

    pub fn label(self) -> &'static str {
        match self {
            Self::Parallel => "Вдоль X",
            Self::Alternate => "Змейка X",
            Self::Cross => "Вдоль Y",
        }
    }

    pub fn passes(
        self,
        part: &Part,
        index: usize,
        diameter: f64,
        ae: f64,
    ) -> Result<Passes, String> {
        match self {
            Self::Parallel => part.passes(index, diameter, ae),
            Self::Alternate | Self::Cross => part.directed_passes(index, diameter, ae, self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfaces::{demo, recognize};
    use camcraft_geometry::geo2d::{Point2, segment_gap};

    #[test]
    fn default_keeps_the_original_draft_and_strategies_round_trip() {
        let part = recognize(&demo().meshes).unwrap();
        let original = part.passes(0, 8.0, 2.8).unwrap();
        let draft = Strategy::default().passes(&part, 0, 8.0, 2.8).unwrap();
        assert_eq!(Strategy::default(), Strategy::Parallel);
        assert_eq!(draft.segments.len(), 34);
        assert_eq!(draft.segments, original.segments);
        assert_eq!(draft.length_mm, original.length_mm);
        for strategy in Strategy::ALL {
            let json = serde_json::to_string(&strategy).unwrap();
            assert_eq!(serde_json::from_str::<Strategy>(&json).unwrap(), strategy);
        }
        assert!(serde_json::from_str::<Strategy>(r#""Unknown""#).is_err());
    }

    #[test]
    fn alternate_reverses_whole_rows_without_linking_the_window() {
        let part = recognize(&demo().meshes).unwrap();
        let parallel = part.passes(0, 8.0, 3.0).unwrap();
        let snake = Strategy::Alternate.passes(&part, 0, 8.0, 3.0).unwrap();
        assert_eq!(snake.length_mm, parallel.length_mm);
        assert_eq!(snake.segments.len(), parallel.segments.len());

        let mut offset = 0;
        let mut reversed_split = false;
        for (index, row) in parallel
            .segments
            .chunk_by(|a, b| a[0][1] == b[0][1])
            .enumerate()
        {
            let actual = &snake.segments[offset..offset + row.len()];
            if index % 2 == 0 {
                assert_eq!(actual, row);
            } else {
                reversed_split |= row.len() > 1;
                for (&[a, b], &span) in row.iter().rev().zip(actual) {
                    assert_eq!(span, [b, a]);
                }
            }
            offset += row.len();
        }
        assert!(reversed_split);
    }

    #[test]
    fn cross_scans_a_translated_plate_along_y_clear_of_all_edges() {
        let mut plate = demo();
        for p in &mut plate.meshes[0].vertices {
            p[0] += 120.0;
            p[1] -= 70.0;
        }
        let part = recognize(&plate.meshes).unwrap();
        let draft = Strategy::Cross.passes(&part, 0, 8.0, 3.0).unwrap();
        let edges = part.outline(0);
        let xy = |[x, y, _]: [f32; 3]| Point2::new(f64::from(x), f64::from(y));
        let mut length = 0.0;
        let mut columns = Vec::new();
        let (mut above, mut below) = (false, false);
        for &[a, b] in &draft.segments {
            assert_eq!((a[2], b[2]), (12.0, 12.0));
            assert_eq!(a[0], b[0]);
            assert!(a[1] < b[1]);
            assert!(a[0] > 74.0 && a[0] < 166.0 && a[1] > -101.0 && b[1] < -39.0);
            for &[p, q] in edges.as_chunks::<2>().0 {
                assert!(segment_gap(xy(a), xy(b), xy(p), xy(q)) > 4.0);
            }
            if (a[0] - 120.0).abs() < 16.0 {
                above |= a[1] > -56.0;
                below |= b[1] < -84.0;
            }
            length += f64::from(b[1]) - f64::from(a[1]);
            columns.push(a[0]);
        }
        columns.dedup();
        assert!(above && below);
        assert!(columns.first().unwrap() < &77.0 && columns.last().unwrap() > &163.0);
        assert!(
            columns
                .windows(2)
                .all(|w| w[0] < w[1] && w[1] - w[0] <= 3.0)
        );
        assert!((length - draft.length_mm).abs() < 1e-8);
    }

    #[test]
    fn all_directions_refuse_missing_faces_invalid_cuts_and_excess_rows() {
        let part = recognize(&demo().meshes).unwrap();
        let wall = part.faces.iter().position(|face| !face.eligible).unwrap();
        for strategy in Strategy::ALL {
            for (face, diameter, ae) in [
                (usize::MAX, 8.0, 3.0),
                (wall, 8.0, 3.0),
                (0, f64::NAN, 3.0),
                (0, 8.0, f64::INFINITY),
                (0, 8.0, 0.0),
                (0, 8.0, 9.0),
                (0, 80.0, 3.0),
                (0, 8.0, 0.001),
            ] {
                assert!(strategy.passes(&part, face, diameter, ae).is_err());
            }
        }
    }
}
