use crate::helpers::*;
use crate::ids::DOT_7_REPAIR_SQUAD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// DOT-7 Repair Squad: Flying
// {1}{W}: Untap target creature. Activate only as a sorcery and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOT_7_REPAIR_SQUAD,
        "DOT-7 Repair Squad",
        "{3}{W}",
        &["Robot"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .activate_only_as_sorcery()
        .activate_only_once_each_turn()
        .with_text(
            "{1}{W}: Untap target creature. Activate only as a sorcery and only once each turn.",
        ),
    )
}
