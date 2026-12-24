use crate::helpers::*;
use crate::ids::BLOOD_ASPIRANT;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Aspirant: Whenever you sacrifice a permanent, put a +1/+1 counter on this creature.
// {1}{R}, {T}, Sacrifice a creature or enchantment: This creature deals 1 damage to target creature. That creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_ASPIRANT,
        "Blood Aspirant",
        "{1}{R}",
        &["Satyr", "Berserker"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you sacrifice a permanent, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::creature(),
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                ])),
            ],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            ]),
        )
        .with_text("{1}{R}, {T}, Sacrifice a creature or enchantment: This creature deals 1 damage to target creature. That creature can't block this turn."),
    )
}
