use crate::helpers::*;
use crate::ids::SKYHUNTER_STRIKE_FORCE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Skyhunter Strike Force: Flying
// Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// Lieutenant — As long as you control your commander, other creatures you control have melee.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYHUNTER_STRIKE_FORCE,
        "Skyhunter Strike Force",
        "{2}{W}",
        &["Cat", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::melee())
    .with_ability(lieutenant(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::melee()),
    })))
}
