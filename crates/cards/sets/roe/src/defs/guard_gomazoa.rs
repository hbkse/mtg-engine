use crate::ids::GUARD_GOMAZOA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Guard Gomazoa: Defender, flying
// Prevent all combat damage that would be dealt to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARD_GOMAZOA,
        "Guard Gomazoa",
        "{2}{U}",
        &["Jellyfish"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: Default::default(),
        then: None,
    }))
}
