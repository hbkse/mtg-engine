use crate::helpers::*;
use crate::ids::PREDATORY_FOCUS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Predatory Focus: You may have creatures you control assign their combat damage this turn as though they weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PREDATORY_FOCUS, "Predatory Focus", "{3}{G}{G}").spell(
        vec![],
        // Chosen once on resolution (ruling); then every blocked creature
        // you control, later arrivals included, assigns its damage that
        // way (rules 113.1b, 510.1c).
        Effect::Optional {
            effect: Box::new(Effect::grant_player_abilities(vec![Ability::Static(
                StaticAbility::as_though_unblocked_forced(creatures_you_control()),
            )])),
        },
    )
}
