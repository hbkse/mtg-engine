use crate::helpers::*;
use crate::ids::PORT_OF_KARFELL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType::Blue;

// Port of Karfell: This land enters tapped.
// {T}: Add {U}.
// {3}{U}{B}{B}, {T}, Sacrifice this land: Mill four cards, then return a creature card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::land(PORT_OF_KARFELL, "Port of Karfell")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}{B}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(4),
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: creature_card_in_your_graveyard(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("{3}{U}{B}{B}, {T}, Sacrifice this land: Mill four cards, then return a creature card from your graveyard to the battlefield tapped."),
        )
}
