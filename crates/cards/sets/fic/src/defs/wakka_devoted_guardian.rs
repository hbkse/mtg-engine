use crate::helpers::*;
use crate::ids::WAKKA_DEVOTED_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wakka, Devoted Guardian: Reach, trample
// Whenever Wakka deals combat damage to a player, destroy up to one target artifact that player controls and put a +1/+1 counter on Wakka.
// Blitzball Captain — At the beginning of your end step, if a counter was put on Wakka this turn, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAKKA_DEVOTED_GUARDIAN, "Wakka, Devoted Guardian", "{2}{G}{W}", &["Human", "Warrior"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Reach, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![
                    TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .triggering_player_controls(),
                    )
                    .optional(),
                ],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    plus_one_counter(Objects::This),
                ]),
            )
            .with_text("Whenever Wakka deals combat damage to a player, destroy up to one target artifact that player controls and put a +1/+1 counter on Wakka."),
        )
        .with_ability(
            // Rule 603.4: checked as the end step begins and as it resolves.
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::CountersPut).object(ObjectFilter::attached_self()),
                ),
                vec![],
                plus_one_counter(Objects::Matching(creatures_you_control().other())),
            )
            .with_text("Blitzball Captain — At the beginning of your end step, if a counter was put on Wakka this turn, put a +1/+1 counter on each other creature you control."),
        )
}
