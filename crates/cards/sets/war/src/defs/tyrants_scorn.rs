use crate::ids::TYRANTS_SCORN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tyrant's Scorn: Choose one —
// • Destroy target creature with mana value 3 or less.
// • Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TYRANTS_SCORN, "Tyrant's Scorn", "{U}{B}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().max_mana_value(3),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
