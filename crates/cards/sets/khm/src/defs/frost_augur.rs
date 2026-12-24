use crate::helpers::*;
use crate::ids::FROST_AUGUR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Frost Augur: {S}, {T}: Look at the top card of your library. If it's a snow card, you may reveal it and put it into your hand. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROST_AUGUR, "Frost Augur", "{U}", &["Human", "Wizard"], 1, 2)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::activated(
                vec![mana("{S}"), Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library().supertype(Supertype::Snow),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{S}, {T}: Look at the top card of your library. If it's a snow card, you may reveal it and put it into your hand."),
        )
}
