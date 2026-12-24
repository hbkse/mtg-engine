use crate::ids::BLADEGRAFT_ASPIRANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Bladegraft Aspirant: Menace
// Equipment spells you cast cost {1} less to cast.
// Activated abilities of Equipment you control that target this creature cost {1} less to activate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADEGRAFT_ASPIRANT,
        "Bladegraft Aspirant",
        "{2}{R}",
        &["Phyrexian", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Equipment"),
        amount: 1,
        per: None,
    }))
    // Rules 602.2b / 601.2f: any activated ability of such an Equipment,
    // judged with its targets.
    .with_ability(Ability::Static(
        StaticAbility::activation_cost_reduction_targeting(
            ObjectFilter::permanent().subtype("Equipment").you_control(),
            ObjectFilter::attached_self(),
            Amount::Fixed(1),
        ),
    ))
}
