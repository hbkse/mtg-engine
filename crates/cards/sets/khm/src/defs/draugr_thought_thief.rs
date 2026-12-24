use crate::ids::DRAUGR_THOUGHT_THIEF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Draugr Thought-Thief: When this creature enters, look at the top card of target player's library. You may put that card into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAUGR_THOUGHT_THIEF,
        "Draugr Thought-Thief",
        "{2}{U}",
        &["Zombie", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Target(0),
                    count: 1,
                },
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, look at the top card of target player's library. You may put that card into their graveyard."),
    )
}
