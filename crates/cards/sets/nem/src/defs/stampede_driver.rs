use crate::helpers::*;
use crate::ids::STAMPEDE_DRIVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Stampede Driver: {1}{G}, {T}, Discard a card: Creatures you control get +1/+1 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAMPEDE_DRIVER,
        "Stampede Driver",
        "{G}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            ]),
        )
        .with_text("{1}{G}, {T}, Discard a card: Creatures you control get +1/+1 and gain trample until end of turn."),
    )
}
