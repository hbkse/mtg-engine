use crate::helpers::*;
use crate::ids::SPIRITUAL_SANCTUARY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Spiritual Sanctuary: At the beginning of each player's upkeep, if that player controls a Plains, they gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIRITUAL_SANCTUARY, "Spiritual Sanctuary", "{2}{W}{W}")
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                one_exists(
                    ObjectFilter::permanent()
                        .subtype("Plains")
                        .triggering_player_controls(),
                ),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of each player's upkeep, if that player controls a Plains, they gain 1 life."),
        )
}
