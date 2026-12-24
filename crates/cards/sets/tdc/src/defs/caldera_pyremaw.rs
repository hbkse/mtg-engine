use crate::helpers::*;
use crate::ids::CALDERA_PYREMAW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Caldera Pyremaw: Flying
// Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. Then this creature deals damage equal to its power to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CALDERA_PYREMAW, "Caldera Pyremaw", "{3}{R}{R}", &["Dragon"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    // Rule 608.2h: its power as it last existed if it's gone.
                    deals_its(Objects::This, DamageTo::Target(0), Quantity::Power),
                ]),
            )
            .with_text("Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. Then this creature deals damage equal to its power to target opponent."),
        )
}
