use crate::ids::PTERON_GHOST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Pteron Ghost: Flying
// Sacrifice this creature: Regenerate target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PTERON_GHOST,
        "Pteron Ghost",
        "{1}{W}",
        &["Dinosaur", "Spirit"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Regenerate target artifact."),
    )
}
