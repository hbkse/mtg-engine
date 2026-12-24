use crate::helpers::*;
use crate::ids::FEARLESS_FLEDGLING;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fearless Fledgling: Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature. It gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEARLESS_FLEDGLING,
        "Fearless Fledgling",
        "{1}{W}",
        &["Griffin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::gain_keyword(Objects::This, Flying),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature. It gains flying until end of turn."),
    )
}
