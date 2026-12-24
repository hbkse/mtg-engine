use crate::helpers::*;
use crate::ids::THE_MANA_RIG;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// The Mana Rig: Whenever you cast a multicolored spell, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// {X}{X}{X}, {T}: Look at the top X cards of your library. Put up to two of them into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_MANA_RIG, "The Mana Rig", "{3}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
                vec![],
                create_powerstones(1),
            )
            .with_text("Whenever you cast a multicolored spell, create a tapped Powerstone token."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{X}{X}{X}"), Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("{X}{X}{X}, {T}: Look at the top X cards of your library. Put up to two of them into your hand and the rest on the bottom of your library in a random order."),
        )
}
