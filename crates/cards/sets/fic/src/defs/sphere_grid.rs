use crate::helpers::*;
use crate::ids::SPHERE_GRID;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Sphere Grid: Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on that creature.
// Unlock Ability — Creatures you control with +1/+1 counters on them have reach and trample.
pub fn card() -> CardDefinition {
    let with_counters = || creatures_you_control().with_counter(CounterKind::PlusOnePlusOne);
    CardDefinition::enchantment(SPHERE_GRID, "Sphere Grid", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                plus_one_counter(Objects::Triggering),
            )
            .with_text("Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on that creature."),
        )
        .with_ability(Ability::grant(with_counters(), Keyword::Reach))
        .with_ability(Ability::grant(with_counters(), Keyword::Trample))
}
