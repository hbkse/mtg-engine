use crate::helpers::*;
use crate::ids::SANCTUARY_LOCKDOWN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sanctuary Lockdown: Humans you control get +1/+1.
// {2}, Tap two untapped Humans you control: Tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SANCTUARY_LOCKDOWN, "Sanctuary Lockdown", "{2}{W}")
        .with_ability(Ability::anthem(ObjectFilter::permanent().you_control().subtype("Human"), 1, 1))
        .with_ability(Ability::activated(
        vec![mana("{2}"), Cost::tap_matching(ObjectFilter::permanent().you_control().subtype("Human"), 2)],
        vec![TargetSpec::object(opponents_creature())],
        Effect::Tap(Objects::Target(0)),
    )
    .with_text("{2}, Tap two untapped Humans you control: Tap target creature an opponent controls."))
}
