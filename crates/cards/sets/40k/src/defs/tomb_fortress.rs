use crate::helpers::*;
use crate::ids::TOMB_FORTRESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;

// Tomb Fortress: This land enters tapped.
// {T}: Add {B}.
// {2}{B}{B}{B}, {T}, Exile this land: Mill four cards, then return a creature card from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(TOMB_FORTRESS, "Tomb Fortress")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}{B}{B}"), Cost::Tap, Cost::ExileThis],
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
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .activate_only_as_sorcery()
            .with_text("{2}{B}{B}{B}, {T}, Exile this land: Mill four cards, then return a creature card from your graveyard to the battlefield. Activate only as a sorcery."),
        )
}
