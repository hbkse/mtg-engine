use crate::helpers::*;
use crate::ids::ABERRANT_MIND_SORCERER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Aberrant Mind Sorcerer: Psionic Spells — When this creature enters, choose target instant or sorcery card in your graveyard, then roll a d20.
// 1—9 | You may put that card on top of your library.
// 10—20 | Return that card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABERRANT_MIND_SORCERER,
        "Aberrant Mind Sorcerer",
        "{4}{U}",
        &["Human", "Elf", "Shaman", "Sorcerer"],
        3,
        4,
    )
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
            Effect::roll_die(
                20,
                vec![
                    (
                        1,
                        9,
                        Effect::Optional {
                            effect: Box::new(Effect::PutIntoLibrary {
                                what: Objects::Target(0),
                                position: LibraryPosition::Top,
                            }),
                        },
                    ),
                    (10, 20, Effect::ReturnToHand(Objects::Target(0))),
                ],
            ),
        )
        .with_text("Psionic Spells — When this creature enters, choose target instant or sorcery card in your graveyard, then roll a d20."),
    )
}
