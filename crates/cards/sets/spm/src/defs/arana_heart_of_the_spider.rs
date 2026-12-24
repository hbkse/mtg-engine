use crate::helpers::*;
use crate::ids::ARANA_HEART_OF_THE_SPIDER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Araña, Heart of the Spider: Whenever you attack, put a +1/+1 counter on target attacking creature.
// Whenever a modified creature you control deals combat damage to a player, exile the top card of your library. You may play that card this turn. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARANA_HEART_OF_THE_SPIDER,
        "Araña, Heart of the Spider",
        "{1}{R}{W}",
        &["Spider", "Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            plus_counter(0),
        )
        .with_text("Whenever you attack, put a +1/+1 counter on target attacking creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().modified(true),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever a modified creature you control deals combat damage to a player, exile the top card of your library. You may play that card this turn."),
    )
}
