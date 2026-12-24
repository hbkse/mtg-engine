use crate::helpers::*;
use crate::ids::SAMUT_VIZIER_OF_NAKTAMUN;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Samut, Vizier of Naktamun: First strike, vigilance, haste
// Whenever a creature you control deals combat damage to a player, if that creature entered this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMUT_VIZIER_OF_NAKTAMUN,
        "Samut, Vizier of Naktamun",
        "{1}{R}{G}",
        &["Human", "Warrior", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance, Keyword::Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::creature().entered_zone_this_turn(),
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, if that creature entered this turn, draw a card."),
    )
}
