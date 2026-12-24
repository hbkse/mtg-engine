use crate::helpers::*;
use crate::ids::MATOPI_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Matopi Golem: {1}: Regenerate this creature. When it regenerates this way, put a -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MATOPI_GOLEM, "Matopi Golem", "{5}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::regenerate_and_when(
                    Objects::This,
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::MinusOneMinusOne,
                        count: Amount::Fixed(1),
                    },
                ),
            )
            .with_text("{1}: Regenerate this creature. When it regenerates this way, put a -1/-1 counter on it."),
        )
}
