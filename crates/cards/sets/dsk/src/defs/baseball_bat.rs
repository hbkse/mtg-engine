use crate::helpers::*;
use crate::ids::BASEBALL_BAT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Baseball Bat: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +1/+1.
// Whenever equipped creature attacks, tap up to one target creature.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BASEBALL_BAT, "Baseball Bat", "{G}{W}", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::creature().optional()],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("Whenever equipped creature attacks, tap up to one target creature."),
        )
}
