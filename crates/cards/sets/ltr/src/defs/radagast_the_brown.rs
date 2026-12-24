use crate::helpers::*;
use crate::ids::RADAGAST_THE_BROWN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality};

// Radagast the Brown: Whenever Radagast or another nontoken creature you control enters, look at the top X cards of your library, where X is that creature's mana value. You may reveal a creature card that doesn't share a creature type with a creature you control from among those cards and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADAGAST_THE_BROWN,
        "Radagast the Brown",
        "{2}{G}{G}",
        &["Avatar", "Wizard"],
        2,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // "Nontoken" qualifies only the other creatures: a token copy of
            // Radagast triggers its own ability.
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature().token(false).other(),
            ])),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                }),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .with(!Predicate::Shares {
                        quality: SharedQuality::CreatureType,
                        with: Box::new(creatures_you_control()),
                        same_controller: false,
                        with_each: false,
                    }),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("Whenever Radagast or another nontoken creature you control enters, look at the top X cards of your library, where X is that creature's mana value. You may reveal a creature card that doesn't share a creature type with a creature you control from among those cards and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
