use crate::helpers::*;
use crate::ids::MERCHANT_SHIP;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Merchant Ship: This creature can't attack unless defending player controls an Island.
// Whenever this creature attacks and isn't blocked, you gain 2 life.
// When you control no Islands, sacrifice this creature.
pub fn card() -> CardDefinition {
    let island = || ObjectFilter::permanent().subtype("Island");
    CardDefinition::creature(MERCHANT_SHIP, "Merchant Ship", "{U}", &["Human"], 0, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(island()),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
                vec![],
                Effect::gain_life(2),
            )
            .with_text("Whenever this creature attacks and isn't blocked, you gain 2 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(control_at_least(
                    island().you_control(),
                    1,
                )))),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When you control no Islands, sacrifice this creature."),
        )
}
