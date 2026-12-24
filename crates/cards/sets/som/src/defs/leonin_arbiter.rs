use crate::ids::LEONIN_ARBITER;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;

// Leonin Arbiter: Players can't search libraries. Any player may pay {2} for that player to ignore this effect until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_ARBITER,
        "Leonin Arbiter",
        "{1}{W}",
        &["Cat", "Cleric"],
        2,
        2,
    )
    // Rules 701.23 / 116.2d.
    .with_ability(Ability::Static(
        StaticAbility::cant_search_libraries_unless_paid(Who::Any, ManaCost::parse("{2}").unwrap()),
    ))
}
