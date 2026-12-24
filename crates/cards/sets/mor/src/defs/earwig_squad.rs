use crate::ids::EARWIG_SQUAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Earwig Squad: Prowl {2}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this turn with a Goblin or Rogue.)
// When this creature enters, if its prowl cost was paid, search target opponent's library for three cards and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARWIG_SQUAD,
        "Earwig Squad",
        "{3}{B}{B}",
        &["Goblin", "Rogue"],
        5,
        3,
    )
    .with_ability(Ability::prowl("{2}{B}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::prowl_cost_paid(),
            vec![TargetSpec::opponent()],
            // Rule 701.23d: three cards with no stated quality: as many as
            // it can find.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library(),
                min: 3,
                max: 3,
                destination: CardDestination::Exile,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
        .with_text("When this creature enters, if its prowl cost was paid, search target opponent's library for three cards and exile them. Then that player shuffles."),
    )
}
