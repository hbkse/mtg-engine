use crate::helpers::*;
use crate::ids::LOXODON_MENDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Loxodon Mender: {W}, {T}: Regenerate target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_MENDER,
        "Loxodon Mender",
        "{5}{W}",
        &["Elephant", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Regenerate target artifact."),
    )
}
