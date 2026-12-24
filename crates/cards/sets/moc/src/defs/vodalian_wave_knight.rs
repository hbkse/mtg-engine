use crate::helpers::*;
use crate::ids::VODALIAN_WAVE_KNIGHT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Vodalian Wave-Knight: Whenever you draw a card, put a +1/+1 counter on each other Merfolk and/or Knight you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_WAVE_KNIGHT,
        "Vodalian Wave-Knight",
        "{2}{W}{U}",
        &["Merfolk", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            plus_one(
                Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Merfolk")
                        .subtype("Knight")
                        .you_control()
                        .other(),
                ),
                1,
            ),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on each other Merfolk and/or Knight you control."),
    )
}
