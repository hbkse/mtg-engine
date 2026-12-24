use crate::ids::MANGARAS_BLESSING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Mangara's Blessing: You gain 5 life.
// When a spell or ability an opponent controls causes you to discard this card, you gain 2 life, and you return this card from your graveyard to your hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MANGARAS_BLESSING, "Mangara's Blessing", "{2}{W}")
        .spell(vec![], Effect::gain_life(5))
        .with_ability(
            Ability::triggered(
                Trigger::DiscardThisCausedBy(Who::Opponent),
                vec![],
                Effect::seq(vec![
                    Effect::gain_life(2),
                    Effect::delayed(DelayedAt::NextEndStep, Effect::ReturnToHand(Objects::This)),
                ]),
            )
            .with_text("When a spell or ability an opponent controls causes you to discard this card, you gain 2 life, and you return this card from your graveyard to your hand at the beginning of the next end step."),
        )
}
