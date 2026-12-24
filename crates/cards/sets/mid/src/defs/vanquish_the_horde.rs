use crate::helpers::*;
use crate::ids::VANQUISH_THE_HORDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vanquish the Horde: This spell costs {1} less to cast for each creature on the battlefield.
// Destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VANQUISH_THE_HORDE, "Vanquish the Horde", "{6}{W}{W}")
        .with_ability(Ability::CostsLessBy(count(ObjectFilter::creature())))
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
}
