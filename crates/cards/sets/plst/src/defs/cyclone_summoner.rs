use crate::ids::CYCLONE_SUMMONER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cyclone Summoner: When this creature enters, if you cast it from your hand, return all permanents to their owners' hands except for Giants, Wizards, and lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYCLONE_SUMMONER,
        "Cyclone Summoner",
        "{5}{U}{U}",
        &["Giant", "Wizard"],
        7,
        7,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::CastFromHand,
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::permanent()
                    .not_subtype("Giant")
                    .not_subtype("Wizard")
                    .not_type(CardType::Land),
            )),
        )
        .with_text("When this creature enters, if you cast it from your hand, return all permanents to their owners' hands except for Giants, Wizards, and lands."),
    )
}
