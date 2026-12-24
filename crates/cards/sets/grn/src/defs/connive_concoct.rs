use crate::helpers::*;
use crate::ids::CONNIVE_CONCOCT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Connive // Concoct
// Connive ({2}{U/B}{U/B}, Sorcery): Gain control of target creature with power 2 or less.
// Concoct ({3}{U}{B}, Sorcery): Surveil 3, then return a creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let id = CONNIVE_CONCOCT;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Connive", "{2}{U/B}{U/B}").spell(
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            // Indefinitely (ruling): it doesn't wear off.
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        ),
        CardDefinition::sorcery(id, "Concoct", "{3}{U}{B}").spell(
            vec![],
            Effect::seq(vec![
                Effect::surveil(3),
                // A card just surveilled into the graveyard counts (ruling).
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
        ),
    )
}
