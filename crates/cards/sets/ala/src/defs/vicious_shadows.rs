use crate::helpers::*;
use crate::ids::VICIOUS_SHADOWS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Vicious Shadows: Whenever a creature dies, you may have this enchantment deal damage to target player equal to the number of cards in that player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VICIOUS_SHADOWS, "Vicious Shadows", "{6}{R}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![TargetSpec::player()],
            // "You may ... target X" is a required target plus Optional.
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Target(0)),
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                    ),
                }),
            },
        )
        .with_text("Whenever a creature dies, you may have this enchantment deal damage to target player equal to the number of cards in that player's hand."),
    )
}
