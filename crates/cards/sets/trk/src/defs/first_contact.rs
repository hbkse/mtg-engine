use crate::helpers::*;
use crate::ids::FIRST_CONTACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::FilterZone;

// First Contact: Mill four cards. You may put a permanent card from among them into your hand. If this spell is the first spell you've cast this game, you gain 2 life. (To mill four cards, put the top four cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRST_CONTACT, "First Contact", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }
            .named("milled"),
            // Rules 701.17a, 701.17c: the cards just milled, wherever they went.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: permanent_card(FilterZone::Any),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            // Rule 601.2i: whatever you cast after it; you didn't cast a copy.
            Effect::when(
                Condition::All(vec![
                    Condition::YouCastIt,
                    Condition::AmountEquals {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::SpellsItsCasterCastBeforeItThisGame,
                        },
                        n: 0,
                    },
                ]),
                Effect::gain_life(2),
            ),
        ]),
    )
}
