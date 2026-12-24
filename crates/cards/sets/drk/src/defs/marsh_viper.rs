use crate::ids::MARSH_VIPER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Marsh Viper: Whenever this creature deals damage to a player, that player gets two poison counters. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARSH_VIPER, "Marsh Viper", "{3}{G}", &["Snake"], 1, 2).with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::poison_counters(PlayerRef::Triggering, 2),
        )
        .with_text("Whenever this creature deals damage to a player, that player gets two poison counters."),
    )
}
