use crate::helpers::*;
use crate::ids::HOWLING_GALEFANG;
use mtg_engine_core::ability::Keyword::{Haste, Vigilance};
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Howling Galefang: Vigilance
// This creature has haste as long as you own a card in exile that has an Adventure.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOWLING_GALEFANG,
        "Howling Galefang",
        "{2}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_exile().you_own().with_adventure()),
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Haste)),
        },
    ))
}
