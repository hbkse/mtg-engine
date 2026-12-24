use crate::ids::GAUNTLET_OF_MIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Gauntlet of Might: Red creatures get +1/+1.
// Whenever a Mountain is tapped for mana, its controller adds an additional {R}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GAUNTLET_OF_MIGHT, "Gauntlet of Might", "{4}")
        .with_ability(Ability::anthem(
            ObjectFilter::creature().color(Color::Red),
            1,
            1,
        ))
        .with_ability(
            // Rule 605.1b: a triggered mana ability; "its controller" is the
            // land's.
            Ability::triggered(
                Trigger::TappedForMana(ObjectFilter::permanent().subtype("Mountain")),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![ManaType::Red]))),
                },
            )
            .with_text(
                "Whenever a Mountain is tapped for mana, its controller adds an additional {R}.",
            ),
        )
}
