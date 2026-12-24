use crate::ids::ALL_GOOD_THINGS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// All Good Things...: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Draw two cards, then exile a card from your hand.
// IV — If all cards exiled with this Saga share a card type, you gain 10 life.
pub fn card() -> CardDefinition {
    let exiled = || Objects::ExiledWithThis;
    CardDefinition::saga(ALL_GOOD_THINGS, "All Good Things...", "{3}{G}{U}")
        .with_ability(
            Ability::chapter(
                &[1, 2, 3],
                vec![],
                Effect::seq(vec![
                    Effect::draw(2),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::ExileWithSource,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("I, II, III — Draw two cards, then exile a card from your hand."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![],
                // Every card exiled with it shares one card type: the
                // greatest number sharing a type is all of them.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(Amount::Aggregate {
                                over: exiled(),
                                what: Aggregate::GreatestNumberSharingACardType,
                            }),
                            Box::new(Amount::Aggregate {
                                over: exiled(),
                                what: Aggregate::Count,
                            }),
                        ),
                        n: 0,
                    },
                    Effect::gain_life(10),
                ),
            )
            .with_text(
                "IV — If all cards exiled with this Saga share a card type, you gain 10 life.",
            ),
        )
}
