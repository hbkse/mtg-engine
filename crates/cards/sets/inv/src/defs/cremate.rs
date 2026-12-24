use crate::ids::CREMATE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cremate: Exile target card from a graveyard.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CREMATE, "Cremate", "{B}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
    )
}
