use crate::ids::PIT_SCORPION;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pit Scorpion: Whenever this creature deals damage to a player, that player gets a poison counter. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PIT_SCORPION, "Pit Scorpion", "{2}{B}", &["Scorpion"], 1, 1)
        .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::poison_counters(PlayerRef::Triggering, 1),
        )
        .with_text(
            "Whenever this creature deals damage to a player, that player gets a poison counter.",
        ),
    )
}
