use crate::helpers::*;
use crate::ids::ERICA_ORTEGAS_PLUCKY_PILOT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Erica Ortegas, Plucky Pilot: Haste
// Whenever Erica Ortegas becomes tapped, you may put a land card from your hand onto the battlefield. If you do, return a land you control to its owner's hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERICA_ORTEGAS_PLUCKY_PILOT,
        "Erica Ortegas, Plucky Pilot",
        "{3}{R}",
        &["Human", "Pilot"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    at_next_end_step(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::permanent().with_type(CardType::Land).you_control(),
                            1,
                        ).named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                ),
            ]),
        )
        .with_text("Whenever Erica Ortegas becomes tapped, you may put a land card from your hand onto the battlefield. If you do, return a land you control to its owner's hand at the beginning of the next end step."),
    )
}
