use crate::helpers::*;
use crate::ids::HAZDUHR_THE_ABBOT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hazduhr the Abbot: {X}, {T}: The next X damage that would be dealt this turn to target white creature you control is dealt to Hazduhr instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAZDUHR_THE_ABBOT,"Hazduhr the Abbot","{3}{W}{W}",&["Human","Cleric"],2,5).legendary()
.with_ability(Ability::activated(vec![mana("{X}"), Cost::Tap], vec![TargetSpec::object(creatures_you_control().color(Color::White))], DamageShield::to(DamageTo::Target(0)).next(Amount::X).redirect_to(DamageTo::Each(ObjectFilter::attached_self())).effect()).with_text("{X}, {T}: The next X damage that would be dealt this turn to target white creature you control is dealt to Hazduhr instead."))
}
