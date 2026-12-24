use crate::helpers::*;
use crate::ids::HAMMER_OF_NAZAHN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hammer of Nazahn: Whenever Hammer of Nazahn or another Equipment you control enters, you may attach that Equipment to target creature you control.
// Equipped creature gets +2/+0 and has indestructible.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HAMMER_OF_NAZAHN, "Hammer of Nazahn", "{4}", "{4}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    of_type("Equipment").you_control(),
                ])),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::Optional {
                    effect: Box::new(Effect::Attach {
                        what: Objects::Triggering,
                        to: Objects::Target(0),
                    }),
                },
            )
            .with_text("Whenever Hammer of Nazahn or another Equipment you control enters, you may attach that Equipment to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Indestructible))
}
