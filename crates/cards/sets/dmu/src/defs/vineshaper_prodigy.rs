use crate::ids::VINESHAPER_PRODIGY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Vineshaper Prodigy: Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
// When this creature enters, if it was kicked, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINESHAPER_PRODIGY,
        "Vineshaper Prodigy",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{1}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("When this creature enters, if it was kicked, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order."),
    )
}
