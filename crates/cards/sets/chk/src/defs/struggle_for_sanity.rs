use crate::helpers::*;
use crate::ids::STRUGGLE_FOR_SANITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Struggle for Sanity: Target opponent reveals their hand. That player exiles a card from it, then you exile a card from it. Repeat this process until all cards in that hand have been exiled. That player returns the cards they exiled this way to their hand and puts the rest into their graveyard.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    let exile_one = |chooser: PlayerRef, pile: &'static str| {
        Effect::seq(vec![
            Effect::choose_objects(chooser, hand(), 1).named("chosen"),
            Effect::exile(Objects::named("chosen")).joining(pile),
        ])
    };
    CardDefinition::sorcery(STRUGGLE_FOR_SANITY, "Struggle for Sanity", "{2}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(hand())),
            Effect::RepeatWhile {
                effect: Box::new(Effect::seq(vec![
                    exile_one(PlayerRef::Target(0), "theirs"),
                    exile_one(PlayerRef::Controller, "yours"),
                ])),
                condition: one_exists(hand()),
            },
            Effect::ReturnToHand(Objects::named("theirs")),
            Effect::PutIntoGraveyard(Objects::named("yours")),
        ]),
    )
}
