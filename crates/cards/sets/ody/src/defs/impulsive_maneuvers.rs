use crate::ids::IMPULSIVE_MANEUVERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Impulsive Maneuvers: Whenever a creature attacks, flip a coin. If you win the flip, the next time that creature would deal combat damage this turn, it deals double that damage instead. If you lose the flip, the next time that creature would deal combat damage this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IMPULSIVE_MANEUVERS, "Impulsive Maneuvers", "{2}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature()),
            vec![],
            Effect::flip_coin(
                Some(DamageShield::dealt_by(Objects::Triggering).combat().next_time().double().effect()),
                Some(DamageShield::dealt_by(Objects::Triggering).combat().next_time().effect()),
            ),
        )
        .with_text("Whenever a creature attacks, flip a coin. If you win the flip, the next time that creature would deal combat damage this turn, it deals double that damage instead. If you lose the flip, the next time that creature would deal combat damage this turn, prevent that damage."),
    )
}
