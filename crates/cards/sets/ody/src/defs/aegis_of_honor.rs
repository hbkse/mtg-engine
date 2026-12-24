use crate::helpers::*;
use crate::ids::AEGIS_OF_HONOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aegis of Honor: {1}: The next time an instant or sorcery spell would deal damage to you this turn, that spell deals that damage to its controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AEGIS_OF_HONOR, "Aegis of Honor", "{W}")
    // Rules 614.9 / 614.5: a redirection used up by the next such event.
    .with_ability(Ability::activated(vec![mana("{1}")], vec![], DamageShield::to(DamageTo::Players(PlayerRef::Controller)).next_time().from_spells(ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery])).redirect_to(DamageTo::ItsController).effect()).with_text("{1}: The next time an instant or sorcery spell would deal damage to you this turn, that spell deals that damage to its controller instead."))
}
