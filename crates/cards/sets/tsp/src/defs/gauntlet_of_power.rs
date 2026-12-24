use crate::ids::GAUNTLET_OF_POWER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger};
use mtg_engine_core::card::Supertype;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Gauntlet of Power: As this artifact enters, choose a color.
// Creatures of the chosen color get +1/+1.
// Whenever a basic land is tapped for mana of the chosen color, its controller adds an additional one mana of that color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GAUNTLET_OF_POWER, "Gauntlet of Power", "{5}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::anthem(
            ObjectFilter::creature().chosen_color(),
            1,
            1,
        ))
        // Rules 106.12a / 605.1b: a triggered mana ability; "its controller"
        // is the land's.
        .with_ability(
            Ability::triggered(
                Trigger::TappedForManaOfChosenColor(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic),
                ),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::produce(ManaProduce::ChosenColor {
                        count: Amount::Fixed(1),
                    })),
                },
            )
            .with_text("Whenever a basic land is tapped for mana of the chosen color, its controller adds an additional one mana of that color."),
        )
}
