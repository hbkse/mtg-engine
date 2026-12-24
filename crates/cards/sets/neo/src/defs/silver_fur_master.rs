use crate::ids::SILVER_FUR_MASTER;
use mtg_engine_core::ability::{Ability, ActivatedKeyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Silver-Fur Master: Ninjutsu {U}{B} ({U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Ninjutsu abilities you activate cost {1} less to activate.
// Other Ninja and Rogue creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVER_FUR_MASTER,
        "Silver-Fur Master",
        "{U}{B}",
        &["Rat", "Ninja"],
        2,
        2,
    )
    .with_ability(Ability::ninjutsu("{U}{B}"))
    // Rules 702.49a / 602.2b / 118.7a: of any source, wherever it is (a
    // ninjutsu card in hand).
    .with_ability(Ability::Static(StaticAbility::KeywordAbilitiesCostLess {
        keyword: ActivatedKeyword::Ninjutsu,
        filter: ObjectFilter::in_zone(FilterZone::Any),
        amount: 1,
        for_each: None,
    }))
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .you_control()
            .other()
            .subtype("Ninja")
            .subtype("Rogue"),
        1,
        1,
    ))
}
