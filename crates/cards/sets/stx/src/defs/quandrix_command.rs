use crate::helpers::*;
use crate::ids::QUANDRIX_COMMAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Quandrix Command: Choose two —
// • Return target creature or planeswalker to its owner's hand.
// • Counter target artifact or enchantment spell.
// • Put two +1/+1 counters on target creature.
// • Target player shuffles up to three target cards from their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUANDRIX_COMMAND, "Quandrix Command", "{1}{G}{U}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::object(creature_or_planeswalker())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Enchantment]),
                )],
                Effect::counter(0),
            ),
            (
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
            ),
            (
                // Rules 700.2d / 601.2c: "their graveyard" is this mode's
                // own target player.
                vec![
                    TargetSpec::player(),
                    TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .owned_by(ControllerFilter::TargetPlayer(0)),
                    )
                    .up_to(Amount::Fixed(3)),
                ],
                Effect::PutIntoLibrary {
                    what: Objects::EachTarget,
                    position: LibraryPosition::Shuffled,
                },
            ),
        ],
    )
}
