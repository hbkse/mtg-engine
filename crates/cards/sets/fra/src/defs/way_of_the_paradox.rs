use crate::ids::WAY_OF_THE_PARADOX;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Way of the Paradox: When Way of the Paradox enters, empower Jace 5. (Put five loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// Whenever you activate a loyalty ability, you gain 1 life. You may play an additional land this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAY_OF_THE_PARADOX, "Way of the Paradox", "{2}{G}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::empower_jace(5))
                .with_text("When Way of the Paradox enters, empower Jace 5."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::activates_ability(Who::You, true),
                vec![],
                Effect::seq(vec![
                    Effect::gain_life(1),
                    Effect::this_turn_only(StaticAbility::AdditionalLand),
                ]),
            )
            .with_text("Whenever you activate a loyalty ability, you gain 1 life. You may play an additional land this turn."),
        )
}
