use crate::ids::HEARTBEAT_OF_SPRING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Heartbeat of Spring: Whenever a player taps a land for mana, that player adds one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEARTBEAT_OF_SPRING, "Heartbeat of Spring", "{2}{G}")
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
