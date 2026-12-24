use crate::helpers::*;
use crate::ids::GORILLA_SHAMAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gorilla Shaman: {X}{X}{1}: Destroy target noncreature artifact with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORILLA_SHAMAN,
        "Gorilla Shaman",
        "{R}",
        &["Ape", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}{X}{1}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_type(CardType::Creature)
                    .mana_value_amount(Amount::X),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{X}{X}{1}: Destroy target noncreature artifact with mana value X."),
    )
}
