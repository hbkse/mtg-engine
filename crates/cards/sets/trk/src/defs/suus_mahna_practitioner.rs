use crate::helpers::*;
use crate::ids::SUUS_MAHNA_PRACTITIONER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Suus Mahna Practitioner: Strange new worlds — {4}{U}, {T}: Tap target creature. This ability costs {X} less to activate, where X is the number of differently named lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUUS_MAHNA_PRACTITIONER,
        "Suus Mahna Practitioner",
        "{2}{U}",
        &["Vulcan", "Officer"],
        3,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent().with_type(CardType::Land).you_control(),
                ),
                what: Aggregate::DistinctNames,
            }),
            ..ActivatedAbility::new(
                vec![mana("{4}{U}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
        })
        .with_text("Strange new worlds — {4}{U}, {T}: Tap target creature. This ability costs {X} less to activate, where X is the number of differently named lands you control."),
    )
}
