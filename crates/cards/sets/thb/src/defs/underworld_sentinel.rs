use crate::helpers::*;
use crate::ids::UNDERWORLD_SENTINEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Underworld Sentinel: Whenever this creature attacks, exile target creature card from your graveyard.
// When this creature dies, put all cards exiled with it onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERWORLD_SENTINEL,
        "Underworld Sentinel",
        "{3}{B}{B}",
        &["Skeleton", "Soldier"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text(
            "Whenever this creature attacks, exile target creature card from your graveyard.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_exile().exiled_with_source(),
            )),
        )
        .with_text("When this creature dies, put all cards exiled with it onto the battlefield."),
    )
}
