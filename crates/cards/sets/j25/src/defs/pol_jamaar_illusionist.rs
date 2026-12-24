use crate::helpers::*;
use crate::ids::POL_JAMAAR_ILLUSIONIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Pol Jamaar, Illusionist: Flying
// When Pol Jamaar enters, choose a creature type. Draw a card for each creature you control of that type.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POL_JAMAAR_ILLUSIONIST,
        "Pol Jamaar, Illusionist",
        "{4}{U}{U}",
        &["Human", "Illusion", "Wizard"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(creatures_you_control().chosen_type()),
                },
            ]),
        )
        .with_text("When Pol Jamaar enters, choose a creature type. Draw a card for each creature you control of that type."),
    )
}
