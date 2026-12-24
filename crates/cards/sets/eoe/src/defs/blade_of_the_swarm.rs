use crate::ids::BLADE_OF_THE_SWARM;
use mtg_engine_core::ability::{Ability, KeywordAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blade of the Swarm: When this creature enters, choose one —
// • Put two +1/+1 counters on this creature.
// • Put target exiled card with warp on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_OF_THE_SWARM,
        "Blade of the Swarm",
        "{3}{B}",
        &["Insect", "Assassin"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::plus_one_counters_on_self(2)),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_exile().with_keyword_ability(KeywordAbility::Warp, true),
                    )],
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Bottom,
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put two +1/+1 counters on this creature.\n• Put target exiled card with warp on the bottom of its owner's library."),
    )
}
