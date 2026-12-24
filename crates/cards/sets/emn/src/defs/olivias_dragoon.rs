use crate::ids::OLIVIAS_DRAGOON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Olivia's Dragoon: Discard a card: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLIVIAS_DRAGOON,
        "Olivia's Dragoon",
        "{1}{B}",
        &["Vampire", "Berserker"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Discard a card: This creature gains flying until end of turn."),
    )
}
