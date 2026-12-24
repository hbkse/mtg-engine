use crate::ids::SENTINEL_OF_LOST_LORE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Sentinel of Lost Lore: When this creature enters, choose one or more —
// • Return target card you own in exile that has an Adventure to your hand.
// • Put target card you don't own in exile that has an Adventure on the bottom of its owner's library.
// • Exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENTINEL_OF_LOST_LORE,
        "Sentinel of Lost Lore",
        "{1}{G}{G}",
        &["Elf", "Knight"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            3,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_exile().you_own().with_adventure(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_exile()
                            .owned_by(ControllerFilter::Opponent)
                            .with_adventure(),
                    )],
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Bottom,
                    },
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    )),
                ),
            ],
        )
        .choosing_at_least(1)
        .with_text("When this creature enters, choose one or more —\n• Return target card you own in exile that has an Adventure to your hand.\n• Put target card you don't own in exile that has an Adventure on the bottom of its owner's library.\n• Exile target player's graveyard."),
    )
}
