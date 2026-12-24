use crate::helpers::*;
use crate::ids::EARTH_RIFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Earth Rift: Destroy target land.
// Flashback {5}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EARTH_RIFT, "Earth Rift", "{3}{R}")
        .spell(vec![target_land()], Effect::Destroy(Objects::Target(0)))
        .with_ability(Ability::flashback("{5}{R}{R}"))
}
