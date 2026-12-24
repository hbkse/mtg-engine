use crate::ids::TIVADARS_CRUSADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tivadar's Crusade: Destroy all Goblins.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIVADARS_CRUSADE, "Tivadar's Crusade", "{1}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().subtype("Goblin"),
        )),
    )
}
