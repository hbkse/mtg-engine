use crate::helpers::*;
use crate::ids::COMPEL_BRUTALITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Compel Brutality: Choose one —
// • Target creature you control deals damage equal to its power to target creature or planeswalker an opponent controls.
// • Target planeswalker you control deals damage equal to its loyalty to target creature or planeswalker an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMPEL_BRUTALITY, "Compel Brutality", "{1}{G}").modal(vec![
        (
            vec![
                TargetSpec::creature().you_control(),
                creature_or_planeswalker_opponent(),
            ],
            deals_its(0, 1, Quantity::Power),
        ),
        (
            // Rule 306.5c: a planeswalker's loyalty is its loyalty counters.
            vec![
                TargetSpec::object(planeswalker().you_control()),
                creature_or_planeswalker_opponent(),
            ],
            deals_its(0, 1, Quantity::Counters(CounterKind::Loyalty)),
        ),
    ])
}

/// "Target creature or planeswalker an opponent controls".
fn creature_or_planeswalker_opponent() -> TargetSpec {
    TargetSpec::object(
        ObjectFilter::creature()
            .with_type(CardType::Planeswalker)
            .opponent_controls(),
    )
}
