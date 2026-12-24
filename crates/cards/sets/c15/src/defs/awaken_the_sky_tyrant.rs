use crate::helpers::*;
use crate::ids::AWAKEN_THE_SKY_TYRANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Awaken the Sky Tyrant: When a source an opponent controls deals damage to you, sacrifice this enchantment. If you do, create a 5/5 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AWAKEN_THE_SKY_TYRANT, "Awaken the Sky Tyrant", "{3}{R}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::in_zone(FilterZone::Any).opponent_controls(),
                None,
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::This),
                Effect::when(
                    Condition::YouSacrificedThisWay,
                    Effect::create_tokens(token("c15", token_ids::DRAGON_5_5_RED), 1),
                ),
            ]),
        )
        .with_text("When a source an opponent controls deals damage to you, sacrifice this enchantment. If you do, create a 5/5 red Dragon creature token with flying."),
    )
}
