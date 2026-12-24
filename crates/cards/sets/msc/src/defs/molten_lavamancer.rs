use crate::helpers::*;
use crate::ids::MOLTEN_LAVAMANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Molten Lavamancer: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever a source you control deals noncombat damage to one or more of your opponents during your turn, you create a 1/1 red Elemental creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLTEN_LAVAMANCER,
        "Molten Lavamancer",
        "{2}{R}",
        &["Elemental", "Warlock", "Villain"],
        2,
        3,
    )
    .with_ability(Ability::prowess())
    .with_ability(
        // Rule 603.2h: it triggers only once each turn.
        Ability::triggered_once_per_turn(
            Trigger::While {
                trigger: Box::new(Trigger::deals_damage(
                    ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    Some(false),
                    DamageRecipient::Player(Who::Opponent),
                )),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::create_tokens(token("msc", token_ids::ELEMENTAL_1_1_RED), 1),
        )
        .with_text("Whenever a source you control deals noncombat damage to one or more of your opponents during your turn, you create a 1/1 red Elemental creature token. This ability triggers only once each turn."),
    )
}
