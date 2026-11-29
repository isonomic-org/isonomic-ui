// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pure parts of comparing models: how speed, price and context turn
//! into five-step meters, what a conversation would cost on each model, and
//! how those numbers read.

use super::{Capability, ModelOption, STEPS};

/// The headings of the three meters a comparison draws.
pub(super) const COMPARE_COLUMNS: [&str; 3] = ["Speed", "$ / 1M", "Context"];

/// Whether the picker compares models by the numbers they carry: no named
/// meter columns, and at least one model with a speed, a price or a context
/// window.
pub(super) fn compares(models: &[ModelOption], columns: usize) -> bool {
    columns == 0
        && models
            .iter()
            .any(|model| model.speed.is_some() || model.price.is_some() || model.context.is_some())
}

/// How many of five steps a value lights between the smallest and largest on
/// offer: at least one, and all five when every model is the same. Prices and
/// context windows spread over orders of magnitude, so they go on a log
/// scale.
pub(super) fn segments(value: f64, min: f64, max: f64, log: bool) -> u8 {
    if max <= min {
        return STEPS as u8;
    }
    let share = if log {
        let (value, min, max) = (value.max(1e-9), min.max(1e-9), max.max(1e-9));
        (value.ln() - min.ln()) / (max.ln() - min.ln())
    } else {
        (value - min) / (max - min)
    };
    1 + (share.clamp(0., 1.) * (STEPS - 1) as f64).round() as u8
}

/// One price for a model: input and output weighted three to one, the way
/// chat traffic usually runs.
pub(super) fn blended(input: f32, output: f32) -> f64 {
    (3. * input as f64 + output as f64) / 4.
}

/// Each model's three meters, measured against every model on offer so a
/// search does not rescale them. A model without a number lights none.
pub(super) fn compare_ratings(models: &[ModelOption]) -> Vec<Vec<u8>> {
    fn span(values: impl Iterator<Item = f64>) -> (f64, f64) {
        values.fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
    }
    let speeds = span(models.iter().filter_map(|m| m.speed.map(f64::from)));
    let prices = span(
        models
            .iter()
            .filter_map(|m| m.price.map(|(i, o)| blended(i, o))),
    );
    let contexts = span(models.iter().filter_map(|m| m.context.map(|c| c as f64)));
    models
        .iter()
        .map(|model| {
            vec![
                model
                    .speed
                    .map_or(0, |speed| segments(speed as f64, speeds.0, speeds.1, false)),
                model.price.map_or(0, |(i, o)| {
                    segments(blended(i, o), prices.0, prices.1, true)
                }),
                model.context.map_or(0, |context| {
                    segments(context as f64, contexts.0, contexts.1, true)
                }),
            ]
        })
        .collect()
}

/// What a conversation of `usage` tokens (in, out) costs on a model priced
/// per million tokens.
pub(super) fn usage_cost(usage: (u64, u64), price: (f32, f32)) -> f64 {
    (usage.0 as f64 * price.0 as f64 + usage.1 as f64 * price.1 as f64) / 1_000_000.
}

/// A cost in dollars: "<$0.01" for a sliver, cents otherwise.
pub fn cost_words(usd: f64) -> String {
    if usd > 0. && usd < 0.01 {
        "<$0.01".into()
    } else {
        format!("${usd:.2}")
    }
}

/// A price per million tokens: cents under a dollar, trimmed above it.
pub(super) fn money(usd: f32) -> String {
    if usd < 1. {
        format!("${usd:.2}")
    } else {
        let text = format!("{usd:.2}");
        let text = text.trim_end_matches('0').trim_end_matches('.');
        format!("${text}")
    }
}

/// A token count in short words: "940", "12.4k", "200k", "1M", "1.5M".
pub fn short_count(n: u64) -> String {
    fn trim(text: String) -> String {
        if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text
        }
    }
    if n >= 1_000_000 {
        format!("{}M", trim(format!("{:.1}", n as f64 / 1_000_000.)))
    } else if n >= 1_000 {
        let places = if n >= 100_000 { 0 } else { 1 };
        format!("{}k", trim(format!("{:.*}", places, n as f64 / 1_000.)))
    } else {
        n.to_string()
    }
}

/// The change from the chosen model's cost to another's, as a share of the
/// chosen one: "+120%", "−40%" or "±0%".
pub(super) fn delta_words(delta: f64) -> String {
    let sign = if delta > 0. {
        "+"
    } else if delta < 0. {
        "\u{2212}"
    } else {
        "\u{b1}"
    };
    format!("{sign}{}%", (delta.abs() * 100.).round() as i64)
}

/// Which way a cost change leans: cheaper below half a percent down, dearer
/// above half a percent up, the same between.
pub(super) fn delta_lean(delta: f64) -> std::cmp::Ordering {
    if delta < -0.005 {
        std::cmp::Ordering::Less
    } else if delta > 0.005 {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
}

/// The capabilities a model lacks of those the conversation needs.
pub(super) fn missing<'a>(
    model: &ModelOption,
    requires: &'a [(Capability, isonomic_ui::SharedString)],
) -> Vec<&'a (Capability, isonomic_ui::SharedString)> {
    requires
        .iter()
        .filter(|(capability, _)| !model.capabilities.contains(capability))
        .collect()
}

/// The footer line for the model in focus: what it lacks first, its numbers
/// otherwise.
pub(super) fn summary(model: &ModelOption) -> String {
    let mut parts = vec![model.name.to_string()];
    parts.extend(
        model
            .speed
            .map(|speed| format!("{} tok/s", speed.round() as i64)),
    );
    parts.extend(
        model
            .price
            .map(|(i, o)| format!("{} / {} per 1M", money(i), money(o))),
    );
    parts.extend(model.context.map(|c| format!("{} ctx", short_count(c))));
    parts.join(" \u{b7} ")
}

/// What a screen reader hears for a compared model's row.
pub(super) fn compare_words(
    model: &ModelOption,
    reason: Option<&str>,
    missing: &[Capability],
) -> String {
    let mut words = vec![model.name.to_string()];
    words.extend(model.provider.as_ref().map(ToString::to_string));
    words.extend(reason.map(|reason| format!("recommended: {reason}")));
    words.extend(
        model
            .speed
            .map(|speed| format!("{} tokens per second", speed.round() as i64)),
    );
    words.extend(
        model
            .price
            .map(|(i, o)| format!("{} input, {} output per million tokens", money(i), money(o))),
    );
    words.extend(model.context.map(|c| format!("{} context", short_count(c))));
    let has: Vec<&str> = model.capabilities.iter().map(|c| c.label()).collect();
    if !has.is_empty() {
        words.push(has.join(", "));
    }
    if !missing.is_empty() {
        let lacks: Vec<&str> = missing.iter().map(|c| c.label()).collect();
        words.push(format!("missing {}", lacks.join(", ")));
    }
    words.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meters_light_one_to_five_steps() {
        assert_eq!(segments(10., 10., 10., false), 5);
        assert_eq!(segments(10., 10., 110., false), 1);
        assert_eq!(segments(110., 10., 110., false), 5);
        assert_eq!(segments(60., 10., 110., false), 3);
        // On a log scale the middle of 1 and 100 is 10.
        assert_eq!(segments(10., 1., 100., true), 3);
        assert_eq!(segments(500., 1., 100., true), 5);
    }

    #[test]
    fn prices_weigh_input_three_to_one() {
        assert!((blended(1., 5.) - 2.).abs() < 1e-9);
    }

    #[test]
    fn ratings_come_from_the_numbers_against_every_model() {
        let models = vec![
            ModelOption::new("a", "A")
                .speed(200.)
                .price(0.25, 1.25)
                .context_window(1_000_000),
            ModelOption::new("b", "B")
                .speed(40.)
                .price(15., 75.)
                .context_window(200_000),
            ModelOption::new("c", "C"),
        ];
        let ratings = compare_ratings(&models);
        assert_eq!(ratings[0], [5, 1, 5]);
        assert_eq!(ratings[1], [1, 5, 1]);
        assert_eq!(ratings[2], [0, 0, 0]);
        assert!(compares(&models, 0));
        assert!(!compares(&models, 2));
        assert!(!compares(&[ModelOption::new("x", "X")], 0));
    }

    #[test]
    fn costs_and_counts_read_short() {
        assert!((usage_cost((1_000_000, 500_000), (3., 15.)) - 10.5).abs() < 1e-9);
        assert_eq!(cost_words(0.004), "<$0.01");
        assert_eq!(cost_words(0.), "$0.00");
        assert_eq!(cost_words(1.237), "$1.24");
        assert_eq!(money(0.4), "$0.40");
        assert_eq!(money(15.), "$15");
        assert_eq!(money(2.5), "$2.5");
        assert_eq!(short_count(940), "940");
        assert_eq!(short_count(12_400), "12.4k");
        assert_eq!(short_count(32_000), "32k");
        assert_eq!(short_count(200_000), "200k");
        assert_eq!(short_count(1_000_000), "1M");
        assert_eq!(short_count(1_500_000), "1.5M");
    }

    #[test]
    fn a_cost_change_reads_as_a_signed_share() {
        assert_eq!(delta_words(1.2), "+120%");
        assert_eq!(delta_words(-0.4), "\u{2212}40%");
        assert_eq!(delta_words(0.), "\u{b1}0%");
        assert_eq!(delta_lean(-0.1), std::cmp::Ordering::Less);
        assert_eq!(delta_lean(0.001), std::cmp::Ordering::Equal);
        assert_eq!(delta_lean(0.1), std::cmp::Ordering::Greater);
    }

    #[test]
    fn a_compared_row_says_its_numbers_and_gaps() {
        let model = ModelOption::new("a", "Ledger")
            .provider("Harbor")
            .speed(120.)
            .price(3., 15.)
            .context_window(200_000)
            .capabilities([Capability::Tools]);
        let requires = vec![(Capability::Vision, "2 receipts".into())];
        let gaps: Vec<Capability> = missing(&model, &requires).iter().map(|g| g.0).collect();
        assert_eq!(gaps, [Capability::Vision]);
        assert_eq!(
            compare_words(&model, Some("long files"), &gaps),
            "Ledger, Harbor, recommended: long files, 120 tokens per second, \
             $3 input, $15 output per million tokens, 200k context, Tools, missing Vision"
        );
        assert_eq!(
            summary(&model),
            "Ledger \u{b7} 120 tok/s \u{b7} $3 / $15 per 1M \u{b7} 200k ctx"
        );
    }
}
