use crate::helpers::*;
use crate::ids::ASTUTE_TERRAFORMER;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Astute Terraformer: Strange new worlds — {6}: This creature gets +2/+2 until end of turn. This ability costs {X} less to activate, where X is the number of differently named lands you control. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASTUTE_TERRAFORMER,
        "Astute Terraformer",
        "{1}{G}",
        &["Vulcan", "Scientist"],
        2,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                what: Aggregate::DistinctNames,
            }),
            ..ActivatedAbility::new(vec![mana("{6}")], vec![], Effect::pump_self(2, 2))
        })
        .activate_only_once_each_turn()
        .with_text("Strange new worlds — {6}: This creature gets +2/+2 until end of turn. This ability costs {X} less to activate, where X is the number of differently named lands you control. Activate only once each turn."),
    )
}
