use crate::helpers::*;
use crate::ids::KROSAN_WARCHIEF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Krosan Warchief: Beast spells you cast cost {1} less to cast.
// {1}{G}: Regenerate target Beast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_WARCHIEF,
        "Krosan Warchief",
        "{2}{G}",
        &["Beast"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Beast"),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(of_type("Beast"))],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{1}{G}: Regenerate target Beast."),
    )
}
