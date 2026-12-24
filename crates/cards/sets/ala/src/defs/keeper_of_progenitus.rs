use crate::ids::KEEPER_OF_PROGENITUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Keeper of Progenitus: Whenever a player taps a Mountain, Forest, or Plains for mana, that player adds one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_PROGENITUS,
        "Keeper of Progenitus",
        "{3}{G}",
        &["Elf", "Druid"],
        1,
        3,
    )
    .with_ability(
        // Rule 605.1b: a triggered mana ability.
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .subtype("Mountain")
                    .subtype("Forest")
                    .subtype("Plains"),
            ),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)),
            },
        )
        .with_text("Whenever a player taps a Mountain, Forest, or Plains for mana, that player adds one mana of any type that land produced."),
    )
}
