use crate::helpers::*;
use crate::ids::HELLDOZER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Helldozer: {B}{B}{B}, {T}: Destroy target land. If that land was nonbasic, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLDOZER,
        "Helldozer",
        "{3}{B}{B}{B}",
        &["Zombie", "Giant"],
        6,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 608.2h: the land as it last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().not_supertype(Supertype::Basic),
                    },
                    Effect::Untap(Objects::This),
                ),
            ]),
        )
        .with_text(
            "{B}{B}{B}, {T}: Destroy target land. If that land was nonbasic, untap this creature.",
        ),
    )
}
