use crate::helpers::*;
use crate::ids::SYLVAN_ADVOCATE;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Sylvan Advocate: Vigilance
// As long as you control six or more lands, this creature and land creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVAN_ADVOCATE,
        "Sylvan Advocate",
        "{1}{G}",
        &["Elf", "Druid", "Ally"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(self_static(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 6),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::creature()
                    .with(Predicate::Type(vec![CardType::Land]))
                    .you_control(),
            ]),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
