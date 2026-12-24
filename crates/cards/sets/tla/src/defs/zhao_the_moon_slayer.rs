use crate::helpers::*;
use crate::ids::ZHAO_THE_MOON_SLAYER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Zhao, the Moon Slayer: Menace
// Nonbasic lands enter tapped.
// {7}: Put a conqueror counter on Zhao.
// As long as Zhao has a conqueror counter on him, nonbasic lands are Mountains. (They lose all other land types and abilities and have "{T}: Add {R}.")
pub fn card() -> CardDefinition {
    let nonbasic_lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .not_supertype(Supertype::Basic)
    };
    CardDefinition::creature(
        ZHAO_THE_MOON_SLAYER,
        "Zhao, the Moon Slayer",
        "{1}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: nonbasic_lands(),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{7}"))],
            vec![],
            put_counters(Objects::This, named("conqueror"), 1),
        )
        .with_text("{7}: Put a conqueror counter on Zhao."),
    )
    // Rule 305.7: setting a land's subtype removes its other land types
    // and abilities and gives it the Mountain's mana ability.
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("conqueror")),
            },
            n: 1,
        },
        StaticAbility::SetCharacteristics {
            filter: nonbasic_lands(),
            changes: CharacteristicChanges {
                set_subtypes: Some(vec!["Mountain".into()]),
                ..Default::default()
            },
        },
    ))
}
