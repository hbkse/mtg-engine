use crate::ids::CAGED_SUN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Caged Sun: As this artifact enters, choose a color.
// Creatures you control of the chosen color get +1/+1.
// Whenever a land's ability causes you to add one or more mana of the chosen color, add an additional one mana of that color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CAGED_SUN, "Caged Sun", "{6}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().you_control().chosen_color(),
            1,
            1,
        ))
        // Rules 106.12a / 605.1b: a triggered mana ability.
        .with_ability(
            Ability::triggered(
                Trigger::TappedForManaOfChosenColor(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
                vec![],
                Effect::produce(ManaProduce::ChosenColor {
                    count: Amount::Fixed(1),
                }),
            )
            .with_text("Whenever a land's ability causes you to add one or more mana of the chosen color, add an additional one mana of that color."),
        )
}
