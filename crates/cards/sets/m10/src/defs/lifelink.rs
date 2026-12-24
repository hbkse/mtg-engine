use crate::ids::LIFELINK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lifelink: Enchant creature
// Enchanted creature has lifelink. (Damage dealt by the creature also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(LIFELINK, "Lifelink", "{W}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
}
