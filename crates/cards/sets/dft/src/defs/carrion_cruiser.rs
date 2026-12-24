use crate::helpers::*;
use crate::ids::CARRION_CRUISER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;

// Carrion Cruiser: When this Vehicle enters, mill two cards. Then return a creature or Vehicle card from your graveyard to your hand. (To mill two cards, put the top two cards of your library into your graveyard.)
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CARRION_CRUISER, "Carrion Cruiser", "{2}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
                // A choice, not a target: it's chosen as the effect resolves.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_or_vehicle_card(FilterZone::Graveyard).you_own(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]))
            .with_text("When this Vehicle enters, mill two cards. Then return a creature or Vehicle card from your graveyard to your hand."),
        )
        .with_ability(Ability::crew(1))
}
