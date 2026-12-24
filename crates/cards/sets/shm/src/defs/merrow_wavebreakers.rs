use crate::helpers::*;
use crate::ids::MERROW_WAVEBREAKERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Merrow Wavebreakers: {1}{U}, {Q}: This creature gains flying until end of turn. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERROW_WAVEBREAKERS,
        "Merrow Wavebreakers",
        "{4}{U}",
        &["Merfolk", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Untap],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{1}{U}, {Q}: This creature gains flying until end of turn."),
    )
}
