use crate::helpers::*;
use crate::ids::NECROMANTIC_THIRST;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necromantic Thirst: Enchant creature
// Whenever enchanted creature deals combat damage to a player, you may return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NECROMANTIC_THIRST,
        "Necromantic Thirst",
        "{2}{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("Whenever enchanted creature deals combat damage to a player, you may return target creature card from your graveyard to your hand."),
    )
}
