use crate::helpers::*;
use crate::ids::WALKER_OF_THE_WASTES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Walker of the Wastes: Trample
// This creature gets +1/+1 for each land you control named Wastes.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKER_OF_THE_WASTES,
        "Walker of the Wastes",
        "{4}{C}",
        &["Eldrazi"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .named("Wastes")
                .you_control(),
        ),
        toughness: count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .named("Wastes")
                .you_control(),
        ),
    }))
}
