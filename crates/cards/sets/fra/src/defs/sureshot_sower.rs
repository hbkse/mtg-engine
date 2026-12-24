use crate::helpers::*;
use crate::ids::SURESHOT_SOWER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sureshot Sower: Reach
// {3}{G}, Discard this card: Destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURESHOT_SOWER,
        "Sureshot Sower",
        "{1}{G}",
        &["Human", "Archer"],
        3,
        1,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}"), Cost::DiscardThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{3}{G}, Discard this card: Destroy target creature with flying."),
    )
}
