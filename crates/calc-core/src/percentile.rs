//! Bucket-basierte Perzentil-Schätzung für die In-Process-Histogramme.
//!
//! Die Histogramme der Dienste zählen Werte in explizite Buckets; die Grenzen
//! definiert jeder Dienst in seiner Telemetrie. Ein exaktes Perzentil ist daraus
//! nicht rekonstruierbar; geschätzt wird per linearer Interpolation innerhalb
//! des getroffenen Buckets. Die Annahmen sind hier ausdrücklich benannt und
//! nicht still: leere Verteilungen liefern [`None`], das erste Bucket beginnt
//! bei 0 (Dauern sind nicht negativ), und der offene Bucket endet beim
//! größten beobachteten Wert.

/// Schätzt ein Perzentil aus den Zählungen expliziter Buckets.
///
/// `boundaries` sind die aufsteigend sortierten Obergrenzen der endlichen
/// Buckets; `bucket_counts` hat `boundaries.len() + 1` Einträge, wobei
/// `bucket_counts[i]` die Werte bis `boundaries[i]` zählt und der letzte
/// Eintrag die Werte oberhalb der höchsten Grenze. `min` und `max` sind der
/// kleinste und größte beobachtete Wert.
///
/// Das Verfahren:
/// - Ohne beobachtete Werte gibt es keine Schätzung (`None`); der Aufrufer
///   exportiert dann keinen Datenpunkt.
/// - `quantile` wird auf `[0, 1]` geklemmt; `0` liefert `min`, `1` liefert
///   `max`, und genau ein beobachteter Wert liefert exakt diesen Wert.
/// - Sonst wird die Zielposition `quantile * count` im getroffenen Bucket
///   linear zwischen dessen Unter- und Obergrenze interpoliert; das Ergebnis
///   wird auf `[min, max]` geklemmt.
pub fn percentile(
    boundaries: &[f64],
    bucket_counts: &[u64],
    min: f64,
    max: f64,
    quantile: f64,
) -> Option<f64> {
    let total: u64 = bucket_counts.iter().sum();
    if total == 0 {
        return None;
    }
    let quantile = quantile.clamp(0.0, 1.0);
    if quantile == 0.0 {
        return Some(min);
    }
    if quantile == 1.0 || total == 1 {
        return Some(max);
    }

    let rank = quantile * total as f64;
    let mut before = 0u64;
    for (index, &count) in bucket_counts.iter().enumerate() {
        let after = before + count;
        if count > 0 && rank <= after as f64 {
            let lower = if index == 0 {
                // Dauern sind nicht negativ; das erste Bucket beginnt bei 0.
                0.0
            } else {
                boundaries.get(index - 1).copied().unwrap_or(0.0)
            };
            // Der offene Bucket endet beim größten Wert; ein endlicher
            // Bucket nie oberhalb davon, auch wenn seine Grenze höher liegt.
            let upper = boundaries
                .get(index)
                .copied()
                .unwrap_or(max)
                .min(max)
                .max(lower);
            let position = rank - before as f64;
            let fraction = (position / count as f64).clamp(0.0, 1.0);
            // Kein beobachteter Wert liegt außerhalb von [min, max]. Das
            // erste Bucket beginnt nominell bei 0 und kann die Interpolation
            // daher unter `min` drücken; das Ergebnis wird geklemmt.
            let estimate = lower + fraction * (upper - lower);
            return Some(estimate.clamp(min, max));
        }
        before = after;
    }
    Some(max)
}

#[cfg(test)]
mod tests {
    use super::percentile;

    const BOUNDARIES: &[f64] = &[10.0, 100.0];

    #[test]
    fn empty_distribution_has_no_estimate() {
        assert_eq!(percentile(BOUNDARIES, &[0, 0, 0], 0.0, 0.0, 0.5), None);
    }

    #[test]
    fn single_value_is_returned_exactly() {
        assert_eq!(percentile(BOUNDARIES, &[1, 0, 0], 4.0, 4.0, 0.5), Some(4.0));
    }

    #[test]
    fn quantile_is_clamped_to_min_and_max() {
        let counts = [1, 1, 0];
        assert_eq!(percentile(BOUNDARIES, &counts, 3.0, 60.0, -1.0), Some(3.0));
        assert_eq!(percentile(BOUNDARIES, &counts, 3.0, 60.0, 2.0), Some(60.0));
    }

    #[test]
    fn median_of_two_values_in_the_first_bucket_is_interpolated() {
        // Zielposition 1 von 2 im Bucket [0, 10], durch den größten Wert 9
        // nach oben begrenzt: halbe Strecke zwischen 0 und 9.
        assert_eq!(percentile(BOUNDARIES, &[2, 0, 0], 1.0, 9.0, 0.5), Some(4.5));
    }

    #[test]
    fn open_bucket_is_bounded_by_the_largest_value() {
        // Zielposition 2.5 von 5, Bucket [10, max=40]: halbe Strecke.
        assert_eq!(
            percentile(BOUNDARIES, &[0, 5, 0], 20.0, 40.0, 0.5),
            Some(25.0)
        );
    }

    #[test]
    fn rank_on_a_bucket_edge_returns_the_edge() {
        // Zielposition 2 von 4 liegt genau auf der Grenze 10.
        assert_eq!(
            percentile(BOUNDARIES, &[2, 2, 0], 1.0, 50.0, 0.5),
            Some(10.0)
        );
    }

    #[test]
    fn estimate_stays_within_the_observed_range() {
        // Das erste Bucket reicht nominell bis 100, aber der kleinste
        // beobachtete Wert ist 90: die Schätzung fällt nicht darunter.
        let estimate = percentile(&[100.0], &[10, 0], 90.0, 99.0, 0.01).unwrap();
        assert!(
            (90.0..=99.0).contains(&estimate),
            "Schätzung {estimate} liegt außerhalb von [90, 99]"
        );
    }

    #[test]
    fn missing_open_bucket_count_does_not_panic() {
        // Verteilungen müssen die letzte Zählung nicht materialisiert haben.
        assert_eq!(percentile(BOUNDARIES, &[1], 2.0, 2.0, 0.5), Some(2.0));
    }
}
