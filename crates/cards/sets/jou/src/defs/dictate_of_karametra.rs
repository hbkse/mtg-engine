use crate::ids::DICTATE_OF_KARAMETRA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Dictate of Karametra: Flash
// Whenever a player taps a land for mana, that player adds one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DICTATE_OF_KARAMETRA, "Dictate of Karametra", "{3}{G}{G}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            // Rule 605.1b: a triggered mana ability.
            Ability::triggered(
                Trigger::TappedForMana(ObjectFilter::permanent().with_type(Land)),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)),
                },
            )
            .with_text("Whenever a player taps a land for mana, that player adds one mana of any type that land produced."),
        )
}
