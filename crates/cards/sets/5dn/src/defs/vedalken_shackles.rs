use crate::helpers::*;
use crate::ids::VEDALKEN_SHACKLES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ForAsLongAs;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Vedalken Shackles: You may choose not to untap this artifact during your untap step.
// {2}, {T}: Gain control of target creature with power less than or equal to the number of Islands you control for as long as this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VEDALKEN_SHACKLES, "Vedalken Shackles", "{3}")
.with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
.with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().max_power_amount(count(ObjectFilter::permanent().subtype("Island").you_control())))], Effect::ForAsLongAs { condition: ForAsLongAs::Matches { what: Objects::This, filter: ObjectFilter::permanent().tapped(true) }, effect: Box::new(Effect::GainControl { what: Objects::Target(0), player: PlayerRef::Controller, until_end_of_turn: false }) }).with_text("{2}, {T}: Gain control of target creature with power less than or equal to the number of Islands you control for as long as this artifact remains tapped."))
}
