use crate::ids::STRAY_FROM_HISTORY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stray from History: Choose one —
// • Rewrite the Past — Return one or two target creature and/or Spacecraft cards from your graveyard to your hand.
// • Repair the Timeline — Target opponent reveals their hand. You choose a nonland card from it. Exile that card.
pub fn card() -> CardDefinition {
    let card = || {
        ObjectFilter::card_in_graveyard().you_control().any_of(vec![
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            ObjectFilter::card_in_graveyard().subtype("Spacecraft"),
        ])
    };
    CardDefinition::sorcery(STRAY_FROM_HISTORY, "Stray from History", "{2}{B}").modal(vec![
        (
            // One required target and one optional: one or two.
            vec![
                TargetSpec::object(card()),
                TargetSpec::object(card()).optional(),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
        (
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ),
    ])
}
