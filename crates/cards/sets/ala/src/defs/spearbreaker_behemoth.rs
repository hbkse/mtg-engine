use crate::helpers::*;
use crate::ids::SPEARBREAKER_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spearbreaker Behemoth: Indestructible
// {1}: Target creature with power 5 or greater gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPEARBREAKER_BEHEMOTH,
        "Spearbreaker Behemoth",
        "{5}{G}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(5))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text(
            "{1}: Target creature with power 5 or greater gains indestructible until end of turn.",
        ),
    )
}
