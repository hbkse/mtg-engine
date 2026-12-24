use crate::helpers::*;
use crate::ids::HOMEWARD_PATH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Homeward Path: {T}: Add {C}.
// {T}: Each player gains control of all creatures they own.
pub fn card() -> CardDefinition {
    CardDefinition::land(HOMEWARD_PATH, "Homeward Path")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Matching(
                            ObjectFilter::creature().owned_by(ControllerFilter::ThatPlayer),
                        ),
                        player: PlayerRef::ThatPlayer,
                        until_end_of_turn: false,
                    }),
                },
            )
            .with_text("{T}: Each player gains control of all creatures they own."),
        )
}
