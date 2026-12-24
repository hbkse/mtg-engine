use crate::helpers::*;
use crate::ids::JESKAI_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Jeskai Charm: Choose one —
// • Put target creature on top of its owner's library.
// • Jeskai Charm deals 4 damage to target opponent or planeswalker.
// • Creatures you control get +1/+1 and gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JESKAI_CHARM, "Jeskai Charm", "{U}{R}{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        ),
        (
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(planeswalker()),
            ]))],
            Effect::damage(4, 0),
        ),
        (
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Lifelink,
                ),
            ]),
        ),
    ])
}
