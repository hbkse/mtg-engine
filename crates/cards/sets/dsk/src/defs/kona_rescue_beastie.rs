use crate::helpers::*;
use crate::ids::KONA_RESCUE_BEASTIE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::FilterZone;

// Kona, Rescue Beastie: Survival — At the beginning of your second main phase, if Kona is tapped, you may put a permanent card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KONA_RESCUE_BEASTIE,
        "Kona, Rescue Beastie",
        "{3}{G}",
        &["Beast", "Survivor"],
        4,
        3,
    )
    .legendary()
    .with_ability(survival(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: permanent_card(FilterZone::Hand),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::Stay,
            together: vec![],
        },
        "Survival — At the beginning of your second main phase, if Kona is tapped, you may put a permanent card from your hand onto the battlefield.",
    ))
}
