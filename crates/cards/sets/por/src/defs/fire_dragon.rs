use crate::helpers::*;
use crate::ids::FIRE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fire Dragon: Flying
// When this creature enters, it deals damage to target creature equal to the number of Mountains you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIRE_DRAGON, "Fire Dragon", "{6}{R}{R}{R}", &["Dragon"], 6, 6).with_keywords(&[Keyword::Flying]).with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: count(ObjectFilter::permanent().subtype("Mountain").you_control()) }).with_text("When this creature enters, it deals damage to target creature equal to the number of Mountains you control."))
}
