use crate::helpers::*;
use crate::ids::LIBERATOR_URZAS_BATTLETHOPTER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Liberator, Urza's Battlethopter: Flash
// Flying
// You may cast colorless spells and artifact spells as though they had flash.
// Whenever you cast a spell, if the amount of mana spent to cast that spell is greater than Liberator's power, put a +1/+1 counter on Liberator.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIBERATOR_URZAS_BATTLETHOPTER,
        "Liberator, Urza's Battlethopter",
        "{3}",
        &["Thopter"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::in_zone(FilterZone::Any).with(Predicate::ColorCount {
                min: None,
                max: Some(0),
            }),
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
        ]),
    }))
    .with_ability(
        // Rule 603.4: the spell's mana is checked on resolution too.
        Ability::triggered_if(
            Trigger::you_cast(ObjectFilter::spell()),
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(mana_spent_on(Objects::Triggering)),
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                ),
                n: 1,
            },
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a spell, if the amount of mana spent to cast that spell is greater than Liberator's power, put a +1/+1 counter on Liberator."),
    )
}
