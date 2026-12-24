use crate::ids::FULMINATOR_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fulminator Mage: Sacrifice this creature: Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FULMINATOR_MAGE,
        "Fulminator Mage",
        "{1}{B/R}{B/R}",
        &["Elemental", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Destroy target nonbasic land."),
    )
}
