use crate::helpers::*;
use crate::ids::ACQUISITIONS_EXPERT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Acquisitions Expert: When this creature enters, target opponent reveals a number of cards from their hand equal to the number of creatures in your party. You choose one of those cards. That player discards that card.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(
        ACQUISITIONS_EXPERT,
        "Acquisitions Expert",
        "{1}{B}",
        &["Human", "Rogue"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                // Rule 608.2d: that player picks the cards they reveal.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: their_hand(),
                    count: party_size(),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    their_hand().among(Objects::named("chosen")),
                    1,
                ).named("picked"),
                Effect::DiscardObjects(Objects::named("picked")),
            ]),
        )
        .with_text("When this creature enters, target opponent reveals a number of cards from their hand equal to the number of creatures in your party. You choose one of those cards. That player discards that card."),
    )
}
