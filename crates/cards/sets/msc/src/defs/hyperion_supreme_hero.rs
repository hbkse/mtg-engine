use crate::ids::HYPERION_SUPREME_HERO;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hyperion, Supreme Hero: Flash
// Flying
// If a source would deal damage to you or a Hero you control, prevent all but 1 of that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYPERION_SUPREME_HERO,
        "Hyperion, Supreme Hero",
        "{4}{W}{W}{W}",
        &["Eternal", "Hero"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    // Rule 615.1a: each source's damage to each of them on its own.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::permanent().subtype("Hero").you_control()),
        to_player: Some(Who::You),
        from: None,
        amount: PreventionAmount::AllBut(1),
        then: None,
    }))
}
