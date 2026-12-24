use crate::helpers::*;
use crate::ids::POWER_OF_PERSUASION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Power of Persuasion: Choose target creature an opponent controls, then roll a d20.
// 1—9 | Return it to its owner's hand.
// 10—19 | Its owner puts it on their choice of the top or bottom of their library.
// 20 | Gain control of it until the end of your next turn.
pub fn card() -> CardDefinition {
    // Rules 706.1 / 706.3a.
    CardDefinition::sorcery(POWER_OF_PERSUASION, "Power of Persuasion", "{2}{U}").spell(
        vec![TargetSpec::object(opponents_creature())],
        Effect::roll_die(
            20,
            vec![
                (1, 9, Effect::ReturnToHand(Objects::Target(0))),
                (
                    10,
                    19,
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::OwnerChooses,
                    },
                ),
                (
                    20,
                    20,
                    Effect::UntilEndOfYourNextTurn(Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    })),
                ),
            ],
        ),
    )
}
