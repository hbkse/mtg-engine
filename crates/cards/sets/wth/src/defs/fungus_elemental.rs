use crate::helpers::*;
use crate::ids::FUNGUS_ELEMENTAL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Fungus Elemental: {G}, Sacrifice a Forest: Put a +2/+2 counter on this creature. Activate only if this creature entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUNGUS_ELEMENTAL,
        "Fungus Elemental",
        "{3}{G}",
        &["Fungus", "Elemental"],
        3,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().entered_zone_this_turn(),
            }),
            ..ActivatedAbility::new(
                vec![
                    mana("{G}"),
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Forest").you_control(),
                    ),
                ],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::power_toughness(2, 2),
                    count: Amount::Fixed(1),
                },
            )
        })
        .with_text("{G}, Sacrifice a Forest: Put a +2/+2 counter on this creature. Activate only if this creature entered this turn."),
    )
}
