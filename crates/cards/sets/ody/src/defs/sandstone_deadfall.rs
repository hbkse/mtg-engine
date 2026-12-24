use crate::ids::SANDSTONE_DEADFALL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sandstone Deadfall: {T}, Sacrifice two lands and this artifact: Destroy target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SANDSTONE_DEADFALL, "Sandstone Deadfall", "{3}").with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::sacrifice_permanents(
                    ObjectFilter::permanent().with_type(CardType::Land),
                    2,
                    vec![],
                ),
                Cost::SacrificeThis,
            ],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "{T}, Sacrifice two lands and this artifact: Destroy target attacking creature.",
        ),
    )
}
