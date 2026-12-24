use crate::ids::TRESSERHORN_SKYKNIGHT;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tresserhorn Skyknight: Flying
// Prevent all damage that would be dealt to this creature by creatures with first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRESSERHORN_SKYKNIGHT,
        "Tresserhorn Skyknight",
        "{5}{B}{B}",
        &["Zombie", "Knight"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: Some(ObjectFilter::creature().with_keyword(Keyword::FirstStrike)),
        amount: PreventionAmount::All,
        then: None,
    }))
}
