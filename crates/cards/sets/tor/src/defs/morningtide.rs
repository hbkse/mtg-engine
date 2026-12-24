use crate::ids::MORNINGTIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Morningtide: Exile all graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORNINGTIDE, "Morningtide", "{1}{W}").spell(
        vec![],
        Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
    )
}
