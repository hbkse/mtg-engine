use crate::ids::RECRUITER_OF_THE_GUARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Recruiter of the Guard: When this creature enters, you may search your library for a creature card with toughness 2 or less, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RECRUITER_OF_THE_GUARD, "Recruiter of the Guard", "{2}{W}", &["Human", "Soldier"], 1, 1)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .max_toughness(2),
                    1,
                    CardDestination::Hand,
                )),
            })
            .with_text("When this creature enters, you may search your library for a creature card with toughness 2 or less, reveal it, put it into your hand, then shuffle."),
        )
}
