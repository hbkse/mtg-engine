use crate::ids::CONCEALED_WEAPON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Concealed Weapon: Equipped creature gets +3/+0.
// Disguise {2}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this Equipment is turned face up, attach it to target creature you control.
// Equip {1}{R}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONCEALED_WEAPON, "Concealed Weapon", "{1}{R}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::disguise("{2}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text(
                "When this Equipment is turned face up, attach it to target creature you control.",
            ),
        )
        .with_ability(Ability::equip("{1}{R}"))
}
