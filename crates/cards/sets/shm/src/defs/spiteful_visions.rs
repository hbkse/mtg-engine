use crate::ids::SPITEFUL_VISIONS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Spiteful Visions: At the beginning of each player's draw step, that player draws an additional card.
// Whenever a player draws a card, this enchantment deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPITEFUL_VISIONS, "Spiteful Visions", "{2}{B/R}{B/R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Draw, Who::Any),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each player's draw step, that player draws an additional card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::Any, None),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a player draws a card, this enchantment deals 1 damage to that player."),
        )
}
