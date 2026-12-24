use crate::ids::CORAL_FIGHTERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Coral Fighters: Whenever this creature attacks and isn't blocked, look at the top card of defending player's library. You may put that card on the bottom of that player's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORAL_FIGHTERS,
        "Coral Fighters",
        "{1}{U}",
        &["Merfolk", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::DefendingPlayer,
                    count: 1,
                },
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 1,
                destination: CardDestination::BottomOfLibraryAnyOrder,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, look at the top card of defending player's library. You may put that card on the bottom of that player's library."),
    )
}
