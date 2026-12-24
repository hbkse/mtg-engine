use crate::helpers::*;
use crate::ids::THE_ARCHIMANDRITE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Archimandrite: At the beginning of your upkeep, you gain X life, where X is the number of cards in your hand minus 4.
// Whenever you gain life, each Advisor, Artificer, and Monk you control gains vigilance and gets +X/+0 until end of turn, where X is the amount of life you gained.
// Tap three untapped Advisors, Artificers, and/or Monks you control: Draw a card.
pub fn card() -> CardDefinition {
    let advisor_artificer_or_monk = || {
        ObjectFilter::permanent()
            .subtype("Advisor")
            .subtype("Artificer")
            .subtype("Monk")
            .you_control()
    };
    CardDefinition::creature(THE_ARCHIMANDRITE, "The Archimandrite", "{2}{U}{R}{W}", &["Human", "Advisor"], 0, 5)
.legendary()
.with_ability(Ability::triggered(
    Trigger::your_upkeep(),
    vec![],
    Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::Minus(Box::new(cards_in_your_hand()), Box::new(Amount::Fixed(4))),
    },
).with_text("At the beginning of your upkeep, you gain X life, where X is the number of cards in your hand minus 4."))
.with_ability(Ability::triggered(
    Trigger::gains_life(Who::You, false),
    vec![],
    Effect::seq(vec![
        Effect::gain_keyword(Objects::Matching(advisor_artificer_or_monk()), Keyword::Vigilance),
        Effect::Pump {
            what: Objects::Matching(advisor_artificer_or_monk()),
            power: Amount::EventAmount,
            toughness: Amount::Fixed(0),
        },
    ]),
).with_text("Whenever you gain life, each Advisor, Artificer, and Monk you control gains vigilance and gets +X/+0 until end of turn, where X is the amount of life you gained."))
.with_ability(Ability::activated(
    vec![Cost::tap_matching(advisor_artificer_or_monk().tapped(false), 3)],
    vec![],
    Effect::draw(1),
).with_text("Tap three untapped Advisors, Artificers, and/or Monks you control: Draw a card."))
}
