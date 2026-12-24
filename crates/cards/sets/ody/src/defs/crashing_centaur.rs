use crate::helpers::*;
use crate::ids::CRASHING_CENTAUR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Crashing Centaur: {G}, Discard a card: This creature gains trample until end of turn.
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and has shroud. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRASHING_CENTAUR,
        "Crashing Centaur",
        "{4}{G}{G}",
        &["Centaur"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::DiscardCard],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Trample),
        )
        .with_text("{G}, Discard a card: This creature gains trample until end of turn."),
    )
    .with_ability(threshold_pump(2, 2))
    .with_ability(threshold_keyword(Keyword::Shroud))
}
