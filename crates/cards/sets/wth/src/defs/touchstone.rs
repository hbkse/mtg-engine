use crate::ids::TOUCHSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Touchstone: {T}: Tap target artifact you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOUCHSTONE, "Touchstone", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target artifact you don't control."),
    )
}
