use crate::helpers::*;
use crate::ids::BISON_WHISTLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Bison Whistle: {1}, {T}: Look at the top card of your library. If it's a Bison card, you may put it onto the battlefield. If it's a creature card, you may reveal it and put it into your hand. Otherwise, you may put it into your graveyard.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    let creature = || ObjectFilter::card_in_library().with_type(CardType::Creature);
    let may_put = |filter: ObjectFilter, destination: CardDestination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(1),
        filter,
        min: 0,
        max: 1,
        destination,
        rest: RestDestination::Stay,
        together: vec![],
    };

    CardDefinition::artifact(BISON_WHISTLE, "Bison Whistle", "{1}{G}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                may_put(
                    ObjectFilter::card_in_library()
                        .subtype("Bison")
                        .any_type(&CardType::PERMANENT_TYPES),
                    CardDestination::Battlefield,
                )
                .named("put"),
                // Only while the card is still on top: a Bison left there may yet go to
                // the hand, as a creature card, or to the graveyard, as another card.
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("put"),
                        n: 0,
                    },
                    Effect::if_else(
                        Condition::Matches {
                            what: top(),
                            filter: creature(),
                        },
                        may_put(creature(), CardDestination::Hand),
                        may_put(ObjectFilter::card_in_library(), CardDestination::Graveyard),
                    ),
                ),
            ]),
        )
        .with_text("{1}, {T}: Look at the top card of your library. If it's a Bison card, you may put it onto the battlefield. If it's a creature card, you may reveal it and put it into your hand. Otherwise, you may put it into your graveyard."),
    )
}
