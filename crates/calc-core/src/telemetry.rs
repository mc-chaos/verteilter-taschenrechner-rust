//! Gemeinsame Telemetrie-Bausteine der Dienste.
//!
//! Frontend und Backend halten ihre In-Process-Signale in denselben kleinen
//! Strukturen: ein Bucket-Histogramm für Dauern in Millisekunden und ein
//! begrenzter Ring-Puffer für Spans. Metriknamen, Attribute und Kapazitäten
//! bleiben Sache der Dienste.

use std::collections::VecDeque;

use crate::percentile;

/// Momentaufnahme eines Histogramms in Millisekunden.
#[derive(Debug, Clone, PartialEq)]
pub struct HistogramSnapshot {
    /// Anzahl aufgezeichneter Werte.
    pub count: u64,
    /// Summe aller Werte.
    pub sum_ms: f64,
    /// Kleinster Wert.
    pub min_ms: f64,
    /// Größter Wert.
    pub max_ms: f64,
    /// Zählungen je Bucket: Index `i` zählt die Werte bis zur Grenze `i` der
    /// Bucket-Definition, der letzte Eintrag die Werte darüber.
    pub buckets: Vec<u64>,
}

impl HistogramSnapshot {
    /// Schätzt ein Perzentil aus den Bucket-Zählungen (lineare Interpolation
    /// innerhalb des getroffenen Buckets); ohne Werte `None`.
    pub fn percentile(&self, boundaries: &[f64], quantile: f64) -> Option<f64> {
        percentile::percentile(
            boundaries,
            &self.buckets,
            self.min_ms,
            self.max_ms,
            quantile,
        )
    }
}

/// Histogramm in Millisekunden mit expliziten Buckets.
#[derive(Debug, Clone, Default)]
pub struct Histogram {
    count: u64,
    sum_ms: f64,
    min_ms: f64,
    max_ms: f64,
    bucket_counts: Vec<u64>,
}

impl Histogram {
    /// Zeichnet einen Wert auf; `boundaries` sind die Obergrenzen der
    /// endlichen Buckets.
    pub fn record(&mut self, value_ms: f64, boundaries: &[f64]) {
        if self.count == 0 {
            self.min_ms = value_ms;
            self.max_ms = value_ms;
        } else {
            self.min_ms = self.min_ms.min(value_ms);
            self.max_ms = self.max_ms.max(value_ms);
        }
        self.count += 1;
        self.sum_ms += value_ms;

        let needed = boundaries.len() + 1;
        if self.bucket_counts.len() < needed {
            self.bucket_counts.resize(needed, 0);
        }
        let index = boundaries
            .iter()
            .position(|&boundary| value_ms <= boundary)
            .unwrap_or(boundaries.len());
        self.bucket_counts[index] += 1;
    }

    /// Momentaufnahme des aktuellen Stands.
    pub fn snapshot(&self) -> HistogramSnapshot {
        HistogramSnapshot {
            count: self.count,
            sum_ms: self.sum_ms,
            min_ms: self.min_ms,
            max_ms: self.max_ms,
            buckets: self.bucket_counts.clone(),
        }
    }
}

/// Begrenzter Ring-Puffer für Telemetrie-Einträge.
///
/// Ist die Kapazität erreicht, wird der älteste Eintrag verworfen und in der
/// Zahl der verworfenen Einträge mitgezählt.
#[derive(Debug)]
pub struct RingBuffer<T, const CAPACITY: usize> {
    entries: VecDeque<T>,
    dropped: u64,
}

impl<T, const CAPACITY: usize> Default for RingBuffer<T, CAPACITY> {
    fn default() -> Self {
        Self {
            entries: VecDeque::new(),
            dropped: 0,
        }
    }
}

impl<T, const CAPACITY: usize> RingBuffer<T, CAPACITY> {
    /// Nimmt einen Eintrag auf; bei voller Kapazität fällt der älteste heraus.
    pub fn push(&mut self, entry: T) {
        if self.entries.len() == CAPACITY {
            self.entries.pop_front();
            self.dropped += 1;
        }
        self.entries.push_back(entry);
    }

    /// Kopie aller Einträge (älteste zuerst) und Anzahl verworfener Einträge.
    pub fn snapshot(&self) -> (Vec<T>, u64)
    where
        T: Clone,
    {
        (self.entries.iter().cloned().collect(), self.dropped)
    }
}
