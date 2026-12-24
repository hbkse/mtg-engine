use crate::helpers::*;
use crate::ids::MANTA_RAY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Manta Ray: This creature can't attack unless defending player controls an Island.
// This creature can't be blocked except by blue creatures.
// When you control no Islands, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANTA_RAY, "Manta Ray", "{1}{U}{U}", &["Fish"], 3, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(
                ObjectFilter::permanent().subtype("Island"),
            ),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().not_color(Color::Blue),
            ),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(one_exists(
                    ObjectFilter::permanent().subtype("Island").you_control(),
                )))),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When you control no Islands, sacrifice this creature."),
        )
}
