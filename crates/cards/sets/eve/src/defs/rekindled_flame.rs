use crate::helpers::*;
use crate::ids::REKINDLED_FLAME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rekindled Flame: Rekindled Flame deals 4 damage to any target.
// At the beginning of your upkeep, if an opponent has no cards in hand, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REKINDLED_FLAME, "Rekindled Flame", "{2}{R}{R}")
        .with_ability(
            // Rule 113.6j: it triggers only while this card is in the
            // graveyard; 603.4: the intervening "if".
            Ability::triggered_from_graveyard(
                Trigger::your_upkeep(),
                Some(Condition::ForAnyPlayer {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_hand().controlled_by_that_player()),
                        n: 1,
                    }))),
                }),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::This)),
                },
            )
            .with_text("At the beginning of your upkeep, if an opponent has no cards in hand, you may return this card from your graveyard to your hand."),
        )
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            },
        )
}
