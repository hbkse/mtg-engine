use crate::helpers::*;
use crate::ids::GANDALF_THE_GREY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gandalf the Grey: Whenever you cast an instant or sorcery spell, choose one that hasn't been chosen —
// • You may tap or untap target permanent.
// • Gandalf deals 3 damage to each opponent.
// • Copy target instant or sorcery spell you control. You may choose new targets for the copy.
// • Put Gandalf on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANDALF_THE_GREY,
        "Gandalf the Grey",
        "{3}{U}{R}",
        &["Avatar", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            None,
            vec![
                (
                    vec![TargetSpec::permanent()],
                    Effect::Optional {
                        effect: Box::new(Effect::ChoiceOf(vec![
                            Effect::Tap(Objects::Target(0)),
                            Effect::Untap(Objects::Target(0)),
                        ])),
                    },
                ),
                (vec![], damage_each_opponent(3)),
                (
                    vec![TargetSpec::object(
                        instant_or_sorcery_spell().you_control(),
                    )],
                    Effect::copy_spell(0),
                ),
                (
                    vec![],
                    // Rule 400.7: only the permanent, not the card it has
                    // become if it left the battlefield.
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::attached_self()),
                        position: LibraryPosition::Top,
                    },
                ),
            ],
            true,
        )
        .with_text("Whenever you cast an instant or sorcery spell, choose one that hasn't been chosen —\n• You may tap or untap target permanent.\n• Gandalf deals 3 damage to each opponent.\n• Copy target instant or sorcery spell you control. You may choose new targets for the copy.\n• Put Gandalf on top of its owner's library."),
    )
}
