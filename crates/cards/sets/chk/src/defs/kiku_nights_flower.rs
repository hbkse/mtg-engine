use crate::helpers::*;
use crate::ids::KIKU_NIGHTS_FLOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Kiku, Night's Flower: {2}{B}{B}, {T}: Target creature deals damage to itself equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIKU_NIGHTS_FLOWER,
        "Kiku, Night's Flower",
        "{B}{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Itself,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        )
        .with_text("{2}{B}{B}, {T}: Target creature deals damage to itself equal to its power."),
    )
}
