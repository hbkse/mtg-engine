use crate::helpers::*;
use crate::ids::DR_EGGMAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dr. Eggman: Flying
// At the beginning of your end step, draw a card. Then each opponent faces a villainous choice — That player discards a card, or you may put a Construct, Robot, or Vehicle card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DR_EGGMAN, "Dr. Eggman", "{2}{U}{B}{R}", &["Human", "Scientist"], 3, 6)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    // Rule 701.55a: the opponent chooses either option, even
                    // one that will do nothing, then it's followed; "you"
                    // in it is this ability's controller.
                    Effect::ChosenBy {
                        chooser: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::ChoiceOf(vec![
                            discard_for(1, PlayerRef::EachOpponent),
                            Effect::ChooseCards {
                                chooser: PlayerRef::Controller,
                                from: CardSource::HandOf(PlayerRef::Controller),
                                filter: permanent_card(FilterZone::Hand).any_of(vec![
                                    ObjectFilter::card_in_hand().subtype("Construct"),
                                    ObjectFilter::card_in_hand().subtype("Robot"),
                                    ObjectFilter::card_in_hand().subtype("Vehicle"),
                                ]),
                                min: 0,
                                max: 1,
                                destination: CardDestination::Battlefield,
                                rest: RestDestination::Stay,
                                together: vec![],
                            },
                        ])),
                    },
                ]),
            )
            .with_text("At the beginning of your end step, draw a card. Then each opponent faces a villainous choice — That player discards a card, or you may put a Construct, Robot, or Vehicle card from your hand onto the battlefield."),
        )
}
