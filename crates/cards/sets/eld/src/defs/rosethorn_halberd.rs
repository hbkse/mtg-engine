use crate::ids::ROSETHORN_HALBERD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rosethorn Halberd: When this Equipment enters, attach it to target non-Human creature you control.
// Equipped creature gets +2/+1.
// Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ROSETHORN_HALBERD, "Rosethorn Halberd", "{G}", "{5}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().not_subtype("Human").you_control(),
                )],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text(
                "When this Equipment enters, attach it to target non-Human creature you control.",
            ),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
}
