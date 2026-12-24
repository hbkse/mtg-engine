use crate::helpers::*;
use crate::ids::STEADFAST_ARMASAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Steadfast Armasaur: Vigilance
// {1}{W}, {T}: This creature deals damage equal to its toughness to target creature blocking or blocked by it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEADFAST_ARMASAUR,
        "Steadfast Armasaur",
        "{3}{W}",
        &["Dinosaur"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat_with_source())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("{1}{W}, {T}: This creature deals damage equal to its toughness to target creature blocking or blocked by it."),
    )
}
