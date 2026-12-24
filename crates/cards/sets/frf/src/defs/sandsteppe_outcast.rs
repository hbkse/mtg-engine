use crate::helpers::*;
use crate::ids::SANDSTEPPE_OUTCAST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sandsteppe Outcast: When this creature enters, choose one —
// • Put a +1/+1 counter on this creature.
// • Create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTEPPE_OUTCAST,
        "Sandsteppe Outcast",
        "{2}{W}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one_counter_on(Objects::This)),
                (
                    vec![],
                    Effect::create_tokens(token("frf", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on this creature.\n• Create a 1/1 white Spirit creature token with flying."),
    )
}
