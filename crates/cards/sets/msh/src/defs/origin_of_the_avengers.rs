use crate::helpers::*;
use crate::ids::ORIGIN_OF_THE_AVENGERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Origin of the Avengers: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Scry 2.
// II — You may put a Hero creature card with mana value 3 or less from your hand onto the battlefield. If you don't, draw a card.
// III — Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ORIGIN_OF_THE_AVENGERS, "Origin of the Avengers", "{1}{W}")
        .with_ability(Ability::chapter(&[1], vec![], Effect::scry(2)).with_text("I — Scry 2."))
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand()
                            .with_type(CardType::Creature)
                            .subtype("Hero")
                            .max_mana_value(3),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("taken"),
                            n: 0,
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("II — You may put a Hero creature card with mana value 3 or less from your hand onto the battlefield. If you don't, draw a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                plus_one_counter_on(Objects::Matching(creatures_you_control())),
            )
            .with_text("III — Put a +1/+1 counter on each creature you control."),
        )
}
