use crate::helpers::*;
use crate::ids::DAUGHTER_OF_AUTUMN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Daughter of Autumn: {W}: The next 1 damage that would be dealt to target white creature this turn is dealt to Daughter of Autumn instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAUGHTER_OF_AUTUMN,"Daughter of Autumn","{2}{G}{G}",&["Avatar"],2,4).legendary()
.with_ability(Ability::activated(vec![mana("{W}")], vec![TargetSpec::object(ObjectFilter::creature().color(Color::White))], DamageShield::to(DamageTo::Target(0)).next(Amount::Fixed(1)).redirect_to(DamageTo::Each(ObjectFilter::attached_self())).effect()).with_text("{W}: The next 1 damage that would be dealt to target white creature this turn is dealt to Daughter of Autumn instead."))
}
