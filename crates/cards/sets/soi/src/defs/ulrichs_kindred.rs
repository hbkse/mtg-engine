use crate::helpers::*;
use crate::ids::ULRICHS_KINDRED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Ulrich's Kindred: Trample
// {3}{G}: Target attacking Wolf or Werewolf gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULRICHS_KINDRED,
        "Ulrich's Kindred",
        "{2}{R}",
        &["Wolf"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .attacking()
                    .with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])),
            )],
            Effect::gain_keyword(
                mtg_engine_core::effect::Objects::Target(0),
                Keyword::Indestructible,
            ),
        )
        .with_text(
            "{3}{G}: Target attacking Wolf or Werewolf gains indestructible until end of turn.",
        ),
    )
}
