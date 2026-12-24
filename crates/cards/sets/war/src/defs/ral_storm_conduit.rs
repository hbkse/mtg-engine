use crate::helpers::*;
use crate::ids::RAL_STORM_CONDUIT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Ral, Storm Conduit: Whenever you cast or copy an instant or sorcery spell, Ral deals 1 damage to target opponent or planeswalker.
// +2: Scry 1.
// −2: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        RAL_STORM_CONDUIT,
        "Ral, Storm Conduit",
        "{2}{U}{R}",
        "Ral",
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_or_copies(Who::You, instant_or_sorcery_spell()),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
            ]))],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you cast or copy an instant or sorcery spell, Ral deals 1 damage to target opponent or planeswalker."),
    )
    .with_ability(
        Ability::loyalty(2, vec![], Effect::scry(1)).with_text("+2: Scry 1."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            // Rule 603.7a: a delayed triggered ability; 707.10c: the copy may
            // get new targets.
            Effect::Delayed {
                at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                targets: vec![],
                this_turn: true,
            },
        )
        .with_text("−2: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy."),
    )
}
