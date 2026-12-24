use crate::helpers::*;
use crate::ids::MISSION_BRIEFING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Mission Briefing: Surveil 2, then choose an instant or sorcery card in your graveyard. You may cast it this turn. If that spell would be put into your graveyard, exile it instead. (To surveil 2, look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MISSION_BRIEFING, "Mission Briefing", "{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::surveil(2),
            // Chosen as it resolves, after the surveil: a card just
            // surveilled into the graveyard counts (ruling).
            Effect::choose_objects(
                PlayerRef::Controller,
                instant_or_sorcery_in_your_graveyard(),
                1,
            )
            .named("chosen"),
            Effect::MayPlay {
                what: Objects::named("chosen"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    exiled_instead_of_graveyard: true,
                    ..Default::default()
                },
            },
        ]),
    )
}
