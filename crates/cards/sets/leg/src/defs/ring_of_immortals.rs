use crate::helpers::*;
use crate::ids::RING_OF_IMMORTALS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Ring of Immortals: {3}, {T}: Counter target instant or Aura spell that targets a permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RING_OF_IMMORTALS, "Ring of Immortals", "{5}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .with(Predicate::AnyOf(vec![
                        ObjectFilter::spell().with_type(CardType::Instant),
                        ObjectFilter::spell().subtype("Aura"),
                    ]))
                    .targeting(ObjectFilter::permanent().you_control()),
            )],
            Effect::counter(0),
        )
        .with_text(
            "{3}, {T}: Counter target instant or Aura spell that targets a permanent you control.",
        ),
    )
}
