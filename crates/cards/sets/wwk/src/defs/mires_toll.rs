use crate::helpers::*;
use crate::ids::MIRES_TOLL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mire's Toll: Target player reveals a number of cards from their hand equal to the number of Swamps you control. You choose one of them. That player discards that card.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::sorcery(MIRES_TOLL, "Mire's Toll", "{B}").spell(
        vec![TargetSpec::player()],
        // With no Swamps they reveal nothing (no choice to make).
        Effect::when(
            control_at_least(ObjectFilter::permanent().subtype("Swamp"), 1),
            Effect::seq(vec![
                // Rule 608.2d: that player picks the cards they reveal.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Target(0),
                    filter: their_hand(),
                    count: count(ObjectFilter::permanent().subtype("Swamp").you_control()),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    their_hand().among(Objects::named("chosen")),
                    1,
                )
                .named("picked"),
                Effect::DiscardObjects(Objects::named("picked")),
            ]),
        ),
    )
}
