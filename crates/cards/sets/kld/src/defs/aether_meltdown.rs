use crate::helpers::*;
use crate::ids::AETHER_MELTDOWN;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aether Meltdown: Flash
// Enchant creature or Vehicle
// When this Aura enters, you get {E}{E} (two energy counters).
// Enchanted creature gets -4/-0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        AETHER_MELTDOWN,
        "Aether Meltdown",
        "{1}{U}",
        creature_or_vehicle(),
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
            .with_text("When this Aura enters, you get {E}{E} (two energy counters)."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -4, 0))
}
