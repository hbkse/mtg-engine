use crate::helpers::*;
use crate::ids::LANTERN_OF_REVEALING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Lantern of Revealing: {T}: Add one mana of any color.
// {4}, {T}: Look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped. If you don't put the card onto the battlefield, you may put it on the bottom of your library.
pub fn card() -> CardDefinition {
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
    CardDefinition::artifact(LANTERN_OF_REVEALING, "Lantern of Revealing", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    may_put(
                        ObjectFilter::card_in_library().with_type(CardType::Land),
                        CardDestination::BattlefieldTapped,
                    )
                    .named("put"),
                    // Only the same card: nothing moved, so it's still on top.
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("put"),
                            n: 0,
                        },
                        may_put(
                            ObjectFilter::card_in_library(),
                            CardDestination::BottomOfLibraryAnyOrder,
                        ),
                    ),
                ]),
            )
            .with_text("{4}, {T}: Look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped. If you don't put the card onto the battlefield, you may put it on the bottom of your library."),
        )
}
