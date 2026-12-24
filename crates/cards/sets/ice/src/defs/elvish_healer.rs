use crate::ids::ELVISH_HEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elvish Healer: {T}: Prevent the next 1 damage that would be dealt to any target this turn. If it's a green creature, prevent the next 2 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVISH_HEALER,"Elvish Healer","{2}{W}",&["Elf","Cleric"],1,2)
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::any_target()], Effect::if_else(Condition::Matches { what: Objects::Target(0), filter: ObjectFilter::creature().color(Color::Green) }, Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)), Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)))).with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn. If it's a green creature, prevent the next 2 damage instead."))
}
