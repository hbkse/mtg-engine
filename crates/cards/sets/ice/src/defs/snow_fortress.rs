use crate::helpers::*;
use crate::ids::SNOW_FORTRESS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Snow Fortress: Defender (This creature can't attack.)
// {1}: This creature gets +1/+0 until end of turn.
// {1}: This creature gets +0/+1 until end of turn.
// {3}: This creature deals 1 damage to target creature without flying that's attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNOW_FORTRESS,"Snow Fortress","{5}",&["Wall"],0,4).also_type(CardType::Artifact)
.with_keywords(&[Keyword::Defender])
.with_ability(Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, 0)).with_text("{1}: This creature gets +1/+0 until end of turn."))
.with_ability(Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(0, 1)).with_text("{1}: This creature gets +0/+1 until end of turn."))
.with_ability(Ability::activated(vec![mana("{3}")], vec![TargetSpec::object(ObjectFilter::creature().without_keyword(Keyword::Flying).attacking_player(ControllerFilter::You))], Effect::damage(1, 0)).with_text("{3}: This creature deals 1 damage to target creature without flying that's attacking you."))
}
