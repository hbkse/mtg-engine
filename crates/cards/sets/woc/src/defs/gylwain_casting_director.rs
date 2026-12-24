use crate::helpers::*;
use crate::ids::GYLWAIN_CASTING_DIRECTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, OracleId};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gylwain, Casting Director: Whenever Gylwain or another nontoken creature you control enters, choose one —
// • Create a Royal Role token attached to that creature.
// • Create a Sorcerer Role token attached to that creature.
// • Create a Monster Role token attached to that creature.
pub fn card() -> CardDefinition {
    let create = |role: OracleId| {
        (
            vec![],
            Effect::create_tokens(token("woc", role), 1).attached_to(Objects::Triggering),
        )
    };
    CardDefinition::creature(
        GYLWAIN_CASTING_DIRECTOR,
        "Gylwain, Casting Director",
        "{1}{G}{W}",
        &["Human", "Bard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().other().token(false),
            ])),
            None,
            vec![
                create(token_ids::ROYAL),
                create(token_ids::SORCERER),
                create(token_ids::MONSTER),
            ],
            false,
        )
        .with_text("Whenever Gylwain or another nontoken creature you control enters, choose one —\n• Create a Royal Role token attached to that creature.\n• Create a Sorcerer Role token attached to that creature.\n• Create a Monster Role token attached to that creature."),
    )
}
