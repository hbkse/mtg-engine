use crate::helpers::*;
use crate::ids::SABERTOOTH_COBRA;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Sabertooth Cobra: Whenever this creature deals damage to a player, that player gets a poison counter. The player gets another poison counter at the beginning of their next upkeep unless they pay {2} before that step. (A player with ten or more poison counters loses the game.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABERTOOTH_COBRA,
        "Sabertooth Cobra",
        "{2}{G}",
        &["Snake"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::poison_counters(PlayerRef::Triggering, 1),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins_of(
                        Step::Upkeep,
                        PlayerRef::Triggering,
                    ))),
                    Effect::poison_counters(PlayerRef::Triggering, 1),
                )
                .unless_paid_before(PlayerRef::Triggering, cost("{2}")),
            ]),
        )
        .with_text("Whenever this creature deals damage to a player, that player gets a poison counter. The player gets another poison counter at the beginning of their next upkeep unless they pay {2} before that step."),
    )
}
