use crate::helpers::*;
use crate::ids::VASSALS_DUTY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Vassal's Duty: {1}: The next 1 damage that would be dealt to target legendary creature you control this turn is dealt to you instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VASSALS_DUTY, "Vassal's Duty", "{3}{W}")
.with_ability(Ability::activated(vec![mana("{1}")], vec![TargetSpec::object(creatures_you_control().supertype(Supertype::Legendary))], DamageShield::to(DamageTo::Target(0)).next(Amount::Fixed(1)).redirect_to(DamageTo::Players(PlayerRef::Controller)).effect()).with_text("{1}: The next 1 damage that would be dealt to target legendary creature you control this turn is dealt to you instead."))
}
