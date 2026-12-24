use crate::helpers::*;
use crate::ids::SIGARDA_CHAMPION_OF_LIGHT;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Sigarda, Champion of Light: Flying, trample
// Humans you control get +1/+1.
// Coven — Whenever Sigarda attacks, if you control three or more creatures with different powers, look at the top five cards of your library. You may reveal a Human creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGARDA_CHAMPION_OF_LIGHT,
        "Sigarda, Champion of Light",
        "{1}{G}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Human").you_control(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            coven(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .subtype("Human"),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("Coven — Whenever Sigarda attacks, if you control three or more creatures with different powers, look at the top five cards of your library. You may reveal a Human creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
