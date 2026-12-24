use crate::ids::ARMAGEDDON;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Armageddon: Destroy all lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARMAGEDDON, "Armageddon", "{3}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::permanent().with_type(Land))),
    )
}
