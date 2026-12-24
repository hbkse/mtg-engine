use crate::ids::MANA_FLARE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Mana Flare: Whenever a player taps a land for mana, that player adds one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANA_FLARE, "Mana Flare", "{2}{R}").with_ability(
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
