use crate::ids::TETSUKO_UMEZAWA_FUGITIVE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tetsuko Umezawa, Fugitive: Creatures you control with power or toughness 1 or less can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TETSUKO_UMEZAWA_FUGITIVE,
        "Tetsuko Umezawa, Fugitive",
        "{1}{U}",
        &["Human", "Rogue"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().you_control().any_of(vec![
            ObjectFilter::creature().max_power(1),
            ObjectFilter::creature().max_toughness(1),
        ]),
        restriction: Restriction::CantBeBlocked,
    }))
}
