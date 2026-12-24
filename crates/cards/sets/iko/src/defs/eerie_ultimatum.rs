use crate::helpers::*;
use crate::ids::EERIE_ULTIMATUM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eerie Ultimatum: Return any number of permanent cards with different names from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EERIE_ULTIMATUM, "Eerie Ultimatum", "{W}{W}{B}{B}{B}{G}{G}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Graveyard,
            filter: permanent_card(FilterZone::Graveyard).you_own(),
            min: 0,
            max: 99,
            destination: CardDestination::Battlefield,
            rest: RestDestination::Stay,
            together: vec![Together::DifferentNames],
        },
    )
}
