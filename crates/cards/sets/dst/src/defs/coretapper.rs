use crate::helpers::*;
use crate::ids::CORETAPPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Coretapper: {T}: Put a charge counter on target artifact.
// Sacrifice this creature: Put two charge counters on target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CORETAPPER, "Coretapper", "{2}", &["Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                put_counters(Objects::Target(0), named("charge"), 1),
            )
            .with_text("{T}: Put a charge counter on target artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(artifact())],
                put_counters(Objects::Target(0), named("charge"), 2),
            )
            .with_text("Sacrifice this creature: Put two charge counters on target artifact."),
        )
}
