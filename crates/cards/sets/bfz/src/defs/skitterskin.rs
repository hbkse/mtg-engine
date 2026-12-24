use crate::helpers::*;
use crate::ids::SKITTERSKIN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skitterskin: Devoid (This card has no color.)
// This creature can't block.
// {1}{B}: Regenerate this creature. Activate only if you control another colorless creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKITTERSKIN, "Skitterskin", "{3}{B}", &["Eldrazi", "Drone"], 4, 3)
        .devoid()
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(
            activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::regenerate(Objects::This),
                false,
                false,
                Some(you_control_one(creatures_you_control().colorless().other())),
            )
            .with_text("{1}{B}: Regenerate this creature. Activate only if you control another colorless creature."),
        )
}
