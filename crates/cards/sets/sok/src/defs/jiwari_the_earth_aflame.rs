use crate::helpers::*;
use crate::ids::JIWARI_THE_EARTH_AFLAME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Jiwari, the Earth Aflame: {X}{R}, {T}: Jiwari deals X damage to target creature without flying.
// Channel — {X}{R}{R}{R}, Discard this card: It deals X damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JIWARI_THE_EARTH_AFLAME, "Jiwari, the Earth Aflame", "{3}{R}{R}", &["Spirit"], 3, 3)
.legendary()
.with_ability(Ability::activated(vec![mana("{X}{R}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().without_keyword(Keyword::Flying))], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::X }).with_text("{X}{R}, {T}: Jiwari deals X damage to target creature without flying."))
.with_ability(channel("{X}{R}{R}{R}", vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)), amount: Amount::X }, "Channel — {X}{R}{R}{R}, Discard this card: It deals X damage to each creature without flying."))
}
