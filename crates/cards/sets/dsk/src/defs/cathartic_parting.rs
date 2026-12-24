use crate::helpers::*;
use crate::ids::CATHARTIC_PARTING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Cathartic Parting: The owner of target artifact or enchantment an opponent controls shuffles it into their library. You may shuffle up to four target cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    let from_your_graveyard =
        || TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).optional();
    // The cards chosen for targets 1-4, moved together by one instruction.
    let cards = Objects::Matching(
        ObjectFilter::card_in_graveyard().any_of(
            (1..=4)
                .map(|i| ObjectFilter::card_in_graveyard().with(Predicate::IsTarget(i)))
                .collect(),
        ),
    );
    CardDefinition::sorcery(CATHARTIC_PARTING, "Cathartic Parting", "{1}{G}").spell(
        // Rules 601.2c / 115.3: "up to four target cards" is one instance
        // of the word "target", a separate one from the first.
        vec![
            TargetSpec::object(artifact_or_enchantment()).opponent_controls(),
            from_your_graveyard().separate_word(),
            from_your_graveyard(),
            from_your_graveyard(),
            from_your_graveyard(),
        ],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Shuffled,
            },
            // "You may shuffle": chosen as it resolves; accepting shuffles
            // the library even with no card targeted (rule 701.24d).
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: cards,
                    position: LibraryPosition::Shuffled,
                }),
            },
        ]),
    )
}
