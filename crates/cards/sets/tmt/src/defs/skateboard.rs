use crate::ids::SKATEBOARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skateboard: When this Equipment enters, tap target permanent.
// Equipped creature gets +1/+0 and has haste.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKATEBOARD, "Skateboard", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("When this Equipment enters, tap target permanent."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
        .with_ability(Ability::equip("{1}"))
}
