use crate::ids::ENGULFING_SLAGWURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Engulfing Slagwurm: Whenever this creature blocks or becomes blocked by a creature, destroy that creature. You gain life equal to that creature's toughness.
// Rules 509.3b / 509.3d: once for each creature it blocks or is blocked by.
pub fn card() -> CardDefinition {
    let text = "Whenever this creature blocks or becomes blocked by a creature, destroy that creature. You gain life equal to that creature's toughness.";
    CardDefinition::creature(
        ENGULFING_SLAGWURM,
        "Engulfing Slagwurm",
        "{5}{G}{G}",
        &["Wurm"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            engulf(),
        )
        .with_text(text),
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            engulf(),
        )
        .with_text(text),
    )
}

/// "Destroy that creature. You gain life equal to that creature's
/// toughness."
fn engulf() -> Effect {
    Effect::seq(vec![
        Effect::Destroy(Objects::Triggering),
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::Toughness,
            },
        },
    ])
}
