use crate::helpers::*;
use crate::ids::RAUCOUS_ENTERTAINER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Raucous Entertainer: {1}, {T}: Put a +1/+1 counter on each creature you control that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAUCOUS_ENTERTAINER,
        "Raucous Entertainer",
        "{1}{G}",
        &["Plant", "Bard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            plus_one_counter_on(Objects::Matching(
                creatures_you_control().entered_zone_this_turn(),
            )),
        )
        .with_text(
            "{1}, {T}: Put a +1/+1 counter on each creature you control that entered this turn.",
        ),
    )
}
