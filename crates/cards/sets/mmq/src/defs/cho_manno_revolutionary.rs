use crate::ids::CHO_MANNO_REVOLUTIONARY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cho-Manno, Revolutionary: Prevent all damage that would be dealt to Cho-Manno.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHO_MANNO_REVOLUTIONARY,
        "Cho-Manno, Revolutionary",
        "{2}{W}{W}",
        &["Human", "Rebel"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
}
