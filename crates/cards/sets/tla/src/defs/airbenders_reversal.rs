use crate::ids::AIRBENDERS_REVERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Airbender's Reversal: Choose one —
// • Destroy target attacking creature.
// • Airbend target creature you control. (Exile it. While it's exiled, its owner may cast it for {2} rather than its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(AIRBENDERS_REVERSAL, "Airbender's Reversal", "{1}{W}")
        .with_subtypes(&["Lesson"])
        .modal(vec![
            (
                vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::creature().you_control()],
                Effect::airbend(Objects::Target(0)),
            ),
        ])
}
