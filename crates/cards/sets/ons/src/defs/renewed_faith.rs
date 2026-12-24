use crate::ids::RENEWED_FAITH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Renewed Faith: You gain 6 life.
// Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)
// When you cycle this card, you may gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RENEWED_FAITH, "Renewed Faith", "{2}{W}")
        .spell(vec![], Effect::gain_life(6))
        .with_ability(Ability::cycling("{1}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::gain_life(2)),
                },
            )
            .with_text("When you cycle this card, you may gain 2 life."),
        )
}
