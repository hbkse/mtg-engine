use crate::helpers::*;
use crate::ids::FYNN_THE_FANGBEARER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Fynn, the Fangbearer: Deathtouch. Whenever a creature you control with deathtouch deals combat damage to a player, that player gets two poison counters.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FYNN_THE_FANGBEARER,
        "Fynn, the Fangbearer",
        "{1}{G}",
        &["Human", "Warrior"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::triggered(
        Trigger::deals_damage(creatures_you_control().with_keyword(Deathtouch), Some(true), DamageRecipient::Player(Who::Any)),
        vec![],
        Effect::poison_counters(PlayerRef::Triggering, 2),
    ).with_text("Whenever a creature you control with deathtouch deals combat damage to a player, that player gets two poison counters. (A player with ten or more poison counters loses the game.)"))
}
