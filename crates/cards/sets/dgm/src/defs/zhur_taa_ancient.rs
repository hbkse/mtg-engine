use crate::ids::ZHUR_TAA_ANCIENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Zhur-Taa Ancient: Whenever a player taps a land for mana, that player adds one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZHUR_TAA_ANCIENT, "Zhur-Taa Ancient", "{3}{R}{G}", &["Beast"], 7, 5).with_ability(
        // Rule 605.1b: a triggered mana ability.
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)),
            },
        )
        .with_text("Whenever a player taps a land for mana, that player adds one mana of any type that land produced."),
    )
}
