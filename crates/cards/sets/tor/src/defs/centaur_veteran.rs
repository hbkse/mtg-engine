use crate::helpers::*;
use crate::ids::CENTAUR_VETERAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Centaur Veteran: Trample
// {G}, Discard a card: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_VETERAN,
        "Centaur Veteran",
        "{5}{G}",
        &["Centaur"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::DiscardCard],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{G}, Discard a card: Regenerate this creature."),
    )
}
