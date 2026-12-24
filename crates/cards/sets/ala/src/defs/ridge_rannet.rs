use crate::ids::RIDGE_RANNET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ridge Rannet: Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIDGE_RANNET, "Ridge Rannet", "{5}{R}{R}", &["Beast"], 6, 4)
        .with_ability(Ability::cycling("{2}"))
}
