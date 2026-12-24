use crate::ids::DAWN_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dawn Elemental: Flying
// Prevent all damage that would be dealt to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWN_ELEMENTAL,
        "Dawn Elemental",
        "{W}{W}{W}{W}",
        &["Elemental"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: None,
    }))
}
