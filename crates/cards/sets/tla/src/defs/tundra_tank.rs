use crate::helpers::*;
use crate::ids::TUNDRA_TANK;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tundra Tank: Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// When this Vehicle enters, target creature you control gains indestructible until end of turn.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TUNDRA_TANK, "Tundra Tank", "{2}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(Ability::firebending(1))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            )
            .with_text("When this Vehicle enters, target creature you control gains indestructible until end of turn."),
        )
        .with_ability(Ability::crew(1))
}
