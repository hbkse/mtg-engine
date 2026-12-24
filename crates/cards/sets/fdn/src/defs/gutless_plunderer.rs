use crate::ids::GUTLESS_PLUNDERER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Gutless Plunderer: Deathtouch. Raid — When this creature enters, if you attacked this turn, look at the top three cards of your library. You may put one of those cards back on top of your library. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUTLESS_PLUNDERER,
        "Gutless Plunderer",
        "{2}{B}",
        &["Skeleton", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::you_attacked_this_turn(),
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 0,
            max: 1,
            destination: CardDestination::TopOfLibrary,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    ).with_text("Raid — When this creature enters, if you attacked this turn, look at the top three cards of your library. You may put one of those cards back on top of your library. Put the rest into your graveyard."))
}
