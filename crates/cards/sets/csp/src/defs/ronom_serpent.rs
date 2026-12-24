use crate::helpers::*;
use crate::ids::RONOM_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ronom Serpent: This creature can't attack unless defending player controls a snow land.
// When you control no snow lands, sacrifice this creature.
pub fn card() -> CardDefinition {
    let snow_land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Snow)
    };
    CardDefinition::creature(RONOM_SERPENT, "Ronom Serpent", "{5}{U}", &["Serpent"], 5, 6)
        .with_supertype(Supertype::Snow)
        // Rule 508.1c.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(snow_land()),
        }))
        .with_ability(
            // Rule 603.8: a state trigger.
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(you_control_one(
                    snow_land().you_control(),
                )))),
                vec![],
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
            )
            .with_text("When you control no snow lands, sacrifice this creature."),
        )
}
