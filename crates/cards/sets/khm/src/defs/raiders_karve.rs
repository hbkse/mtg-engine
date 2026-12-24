use crate::ids::RAIDERS_KARVE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Raiders' Karve: Whenever this Vehicle attacks, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RAIDERS_KARVE, "Raiders' Karve", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("Whenever this Vehicle attacks, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped."),
        )
        .with_ability(Ability::crew(3))
}
