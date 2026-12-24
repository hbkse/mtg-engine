use crate::helpers::*;
use crate::ids::NICK_FURY_AGENT_OF_S_H_I_E_L_D;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Nick Fury, Agent of S.H.I.E.L.D.: Power-up — {W}{U}{B}{R}{G}: Put two +1/+1 counters on Nick Fury, then look at the top seven cards of your library. You may put a Hero, Equipment, or Vehicle card from among them onto the battlefield. If it's a double-faced card, you may transform it. Put the rest on the bottom of your library in a random order. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NICK_FURY_AGENT_OF_S_H_I_E_L_D,
        "Nick Fury, Agent of S.H.I.E.L.D.",
        "{W}",
        &["Human", "Spy", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::power_up(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![],
            Effect::seq(vec![
                plus_one(Objects::This, 2),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(7),
                    filter: ObjectFilter::card_in_library()
                        .subtype("Hero")
                        .subtype("Equipment")
                        .subtype("Vehicle"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }.named("taken"),
                // Rule 701.27d: a card that isn't double-faced doesn't
                // transform, so offering it changes nothing.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::Transform(Objects::named("taken"))),
                    },
                ),
            ]),
        )
        .with_text("Power-up — {W}{U}{B}{R}{G}: Put two +1/+1 counters on Nick Fury, then look at the top seven cards of your library. You may put a Hero, Equipment, or Vehicle card from among them onto the battlefield. If it's a double-faced card, you may transform it. Put the rest on the bottom of your library in a random order."),
    )
}
