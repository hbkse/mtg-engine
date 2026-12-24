use crate::helpers::*;
use crate::ids::COGWORK_TRACKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Cogwork Tracker: Reveal this card as you draft it and note the player who passed it to you.
// This creature attacks each combat if able.
// This creature attacks a player you noted for cards named Cogwork Tracker each combat if able.
pub fn card() -> CardDefinition {
    // No player was noted as it was drafted, so "This creature attacks a player
    // you noted for cards named Cogwork Tracker each combat if able" asks
    // nothing.
    CardDefinition::creature(
        COGWORK_TRACKER,
        "Cogwork Tracker",
        "{4}",
        &["Dog", "Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(refers_to_the_draft())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
