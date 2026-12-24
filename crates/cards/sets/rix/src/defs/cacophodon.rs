use crate::ids::CACOPHODON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cacophodon: Enrage — Whenever this creature is dealt damage, untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CACOPHODON, "Cacophodon", "{3}{G}", &["Dinosaur"], 2, 5).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::permanent()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Enrage — Whenever this creature is dealt damage, untap target permanent."),
    )
}
