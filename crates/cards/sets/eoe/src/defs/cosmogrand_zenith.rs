use crate::helpers::*;
use crate::ids::COSMOGRAND_ZENITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cosmogrand Zenith: Whenever you cast your second spell each turn, choose one —
// • Create two 1/1 white Human Soldier creature tokens.
// • Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COSMOGRAND_ZENITH,
        "Cosmogrand Zenith",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("eoe", token_ids::HUMAN_SOLDIER_1_1_WHITE), 2),
                ),
                (
                    vec![],
                    plus_one_counter_on(Objects::Matching(creatures_you_control())),
                ),
            ],
            false,
        )
        .with_text("Whenever you cast your second spell each turn, choose one —\n• Create two 1/1 white Human Soldier creature tokens.\n• Put a +1/+1 counter on each creature you control."),
    )
}
