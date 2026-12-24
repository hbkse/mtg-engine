use crate::helpers::*;
use crate::ids::GORILLA_PACK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gorilla Pack: This creature can't attack unless defending player controls a Forest.
// When you control no Forests, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GORILLA_PACK, "Gorilla Pack", "{2}{G}", &["Ape"], 3, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(
                ObjectFilter::permanent().subtype("Forest"),
            ),
        }))
        .with_ability(
            // Rule 603.8: a state trigger.
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(you_control_one(
                    ObjectFilter::permanent().subtype("Forest"),
                )))),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When you control no Forests, sacrifice this creature."),
        )
}
