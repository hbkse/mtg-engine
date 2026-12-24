use crate::helpers::*;
use crate::ids::YUNAS_DECISION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec, Together};

// Yuna's Decision: Choose one —
// • Continue the Pilgrimage — Sacrifice a creature. If you do, draw a card, then you may put a creature card and/or a land card from your hand onto the battlefield.
// • Find Another Way — Return one or two target permanent cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let your_permanent_card =
        || TargetSpec::object(permanent_card(FilterZone::Graveyard).you_own());
    CardDefinition::sorcery(YUNAS_DECISION, "Yuna's Decision", "{3}{G}").modal(vec![
        (
            vec![],
            Effect::seq(vec![
                // Not optional: "sacrifice a creature. If you do".
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::YouSacrificedThisWay,
                    Effect::seq(vec![
                        Effect::draw(1),
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandOf(PlayerRef::Controller),
                            filter: ObjectFilter::card_in_hand()
                                .any_type(&[CardType::Creature, CardType::Land]),
                            min: 0,
                            max: 2,
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::Stay,
                            // "A creature card and/or a land card": at most
                            // one of each.
                            together: vec![Together::EachMatchesADifferent(vec![
                                ObjectFilter::card_in_hand().with_type(CardType::Creature),
                                ObjectFilter::card_in_hand().with_type(CardType::Land),
                            ])],
                        },
                    ]),
                ),
            ]),
        ),
        (
            vec![your_permanent_card(), your_permanent_card().optional()],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
