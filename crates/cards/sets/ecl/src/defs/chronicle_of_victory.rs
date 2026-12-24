use crate::helpers::*;
use crate::ids::CHRONICLE_OF_VICTORY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Chronicle of Victory: As Chronicle of Victory enters, choose a creature type.
// Creatures you control of the chosen type get +2/+2 and have first strike and trample.
// Whenever you cast a spell of the chosen type, draw a card.
pub fn card() -> CardDefinition {
    let chosen = || creatures_you_control().chosen_type();
    CardDefinition::artifact(CHRONICLE_OF_VICTORY, "Chronicle of Victory", "{6}")
        .legendary()
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(chosen(), 2, 2))
        .with_ability(Ability::grant(chosen(), FirstStrike))
        .with_ability(Ability::grant(chosen(), Trample))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().chosen_type()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast a spell of the chosen type, draw a card."),
        )
}
