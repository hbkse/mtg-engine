use crate::ids::SHATTERING_PULSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shattering Pulse: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHATTERING_PULSE, "Shattering Pulse", "{1}{R}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
