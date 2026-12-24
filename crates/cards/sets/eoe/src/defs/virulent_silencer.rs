use crate::helpers::*;
use crate::ids::VIRULENT_SILENCER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::Predicate;

// Virulent Silencer: Whenever a nontoken artifact creature you control deals combat damage to a player, that player gets two poison counters. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRULENT_SILENCER,
        "Virulent Silencer",
        "{3}",
        &["Robot", "Assassin"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control()
                    .with(Predicate::Type(vec![CardType::Artifact]))
                    .token(false),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::poison_counters(PlayerRef::Triggering, 2),
        )
        .with_text("Whenever a nontoken artifact creature you control deals combat damage to a player, that player gets two poison counters."),
    )
}
