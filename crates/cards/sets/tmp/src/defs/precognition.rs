use crate::helpers::*;
use crate::ids::PRECOGNITION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Precognition: At the beginning of your upkeep, you may look at the top card of target opponent's library. If you do, you may put that card on the bottom of that player's library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRECOGNITION, "Precognition", "{4}{U}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::LookAt {
                        what: Objects::TopOfLibrary {
                            of: PlayerRef::Target(0),
                            count: Box::new(Amount::Fixed(1)),
                        },
                        player: PlayerRef::Controller,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: Objects::TopOfLibrary {
                                of: PlayerRef::Target(0),
                                count: Box::new(Amount::Fixed(1)),
                            },
                            position: LibraryPosition::Bottom,
                        }),
                    },
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may look at the top card of target opponent's library. If you do, you may put that card on the bottom of that player's library."),
    )
}
