use crate::helpers::*;
use crate::ids::KLAUTH_UNRIVALED_ANCIENT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Klauth, Unrivaled Ancient: Flying, haste
// Whenever Klauth attacks, add X mana in any combination of colors, where X is the total power of attacking creatures. Spend this mana only to cast spells. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KLAUTH_UNRIVALED_ANCIENT,
        "Klauth, Unrivaled Ancient",
        "{5}{R}{G}",
        &["Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::when_attacks(Effect::ProduceMana {
            // Rule 608.2h: the power as it resolves.
            mana: ManaProduce::any_combination(Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().attacking()),
                what: Aggregate::TotalPower,
            }),
            // Rule 106.6.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell()),
                ..ManaRestriction::default()
            }),
            rider: None,
            persistent: true,
        })
        .with_text("Whenever Klauth attacks, add X mana in any combination of colors, where X is the total power of attacking creatures. Spend this mana only to cast spells. Until end of turn, you don't lose this mana as steps and phases end."),
    )
}
