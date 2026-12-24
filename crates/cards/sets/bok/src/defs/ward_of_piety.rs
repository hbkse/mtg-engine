use crate::helpers::*;
use crate::ids::WARD_OF_PIETY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Ward of Piety: Enchant creature
// {1}{W}: The next 1 damage that would be dealt to enchanted creature this turn is dealt to any target instead.
pub fn card() -> CardDefinition {
    CardDefinition::aura(WARD_OF_PIETY, "Ward of Piety", "{1}{W}", ObjectFilter::creature())
.with_ability(Ability::activated(vec![mana("{1}{W}")], vec![TargetSpec::any_target()], DamageShield::to(DamageTo::Each(ObjectFilter::attached())).next(Amount::Fixed(1)).redirect_to(DamageTo::Target(0)).effect()).with_text("{1}{W}: The next 1 damage that would be dealt to enchanted creature this turn is dealt to any target instead."))
}
