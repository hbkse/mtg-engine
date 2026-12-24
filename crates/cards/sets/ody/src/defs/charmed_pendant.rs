use crate::ids::CHARMED_PENDANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};

// Charmed Pendant: {T}, Mill a card: For each colored mana symbol in the milled card's mana cost, add one mana of that color. (Activate only as an instant. For example, if the card's mana cost is {3}{U}{U}{B}, you add {U}{U}{B}.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHARMED_PENDANT, "Charmed Pendant", "{4}")
    // Rule 605.1a: a cost that moves a card from a library: not a mana ability.
    .with_ability(Ability::activated(vec![Cost::Tap, Cost::Mill(1)], vec![], Effect::produce(ManaProduce::ColoredSymbolsOf(Objects::PaidForCost))).activate_only_as_instant().with_text("{T}, Mill a card: For each colored mana symbol in the milled card's mana cost, add one mana of that color."))
}
