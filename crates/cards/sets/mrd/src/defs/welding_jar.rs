use crate::ids::WELDING_JAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Welding Jar: Sacrifice this artifact: Regenerate target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WELDING_JAR, "Welding Jar", "{0}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Sacrifice this artifact: Regenerate target artifact."),
    )
}
