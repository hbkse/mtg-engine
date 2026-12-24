use crate::helpers::*;
use crate::ids::VANNIFAR_EVOLVED_ENIGMA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Vannifar, Evolved Enigma: At the beginning of combat on your turn, choose one —
// • Cloak a card from your hand. (Put it onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
// • Put a +1/+1 counter on each colorless creature you control.
pub fn card() -> CardDefinition {
    // Rule 105.2c: colorless is having none of the five colors.
    let colorless = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ]
    .into_iter()
    .fold(creatures_you_control(), |f: ObjectFilter, c| f.not_color(c));
    CardDefinition::creature(
        VANNIFAR_EVOLVED_ENIGMA,
        "Vannifar, Evolved Enigma",
        "{2}{G}{U}",
        &["Elf", "Ooze", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            vec![
                (
                    vec![],
                    // Rule 701.58a: put it onto the battlefield face down.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::BattlefieldFaceDown(FaceDown::Cloak),
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ),
                (
                    vec![],
                    Effect::PutCounters {
                        on: Objects::Matching(colorless),
                        counter: CounterKind::PlusOnePlusOne,
                        count: mtg_engine_core::effect::Amount::Fixed(1),
                    },
                ),
            ],
            false,
        )
        .with_text("At the beginning of combat on your turn, choose one —\n• Cloak a card from your hand. (Put it onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)\n• Put a +1/+1 counter on each colorless creature you control."),
    )
}
