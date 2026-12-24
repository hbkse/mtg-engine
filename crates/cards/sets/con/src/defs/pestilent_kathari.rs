use crate::helpers::*;
use crate::ids::PESTILENT_KATHARI;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Pestilent Kathari: Flying
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// {2}{R}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PESTILENT_KATHARI,
        "Pestilent Kathari",
        "{2}{B}",
        &["Bird", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{2}{R}: This creature gains first strike until end of turn."),
    )
}
