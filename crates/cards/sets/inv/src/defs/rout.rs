use crate::helpers::*;
use crate::ids::ROUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rout: You may cast this spell as though it had flash if you pay {2} more to cast it.
// Destroy all creatures. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROUT, "Rout", "{3}{W}{W}")
        .with_ability(Ability::FlashIfPaying(cost("{2}")))
        .spell(
            vec![],
            Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature())),
        )
}
