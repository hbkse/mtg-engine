use crate::ids::SERAPH_OF_THE_SWORD;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Seraph of the Sword: Flying
// Prevent all combat damage that would be dealt to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERAPH_OF_THE_SWORD,
        "Seraph of the Sword",
        "{3}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    // Rule 615.1a: a static prevention effect.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: Default::default(),
        then: None,
    }))
}
