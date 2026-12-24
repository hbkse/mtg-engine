use crate::helpers::*;
use crate::ids::MASSACRE_GIRL_MOST_WANTED;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Massacre Girl, Most Wanted: Whenever another creature or planeswalker you control dies, Massacre Girl deals 1 damage to target opponent and you gain 1 life. Whenever an opponent is dealt noncombat damage, put a +1/+1 counter on Massacre Girl.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASSACRE_GIRL_MOST_WANTED,
        "Massacre Girl, Most Wanted",
        "{4}{B}",
        &["Human", "Assassin"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(creature_or_planeswalker().you_control().other()),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![Effect::damage(1, 0), Effect::gain_life(1)]),
        )
        .with_text("Whenever another creature or planeswalker you control dies, Massacre Girl deals 1 damage to target opponent and you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(ObjectFilter::in_zone(FilterZone::Any), Some(false), DamageRecipient::Player(Who::Opponent)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever an opponent is dealt noncombat damage, put a +1/+1 counter on Massacre Girl."),
    )
}
