use crate::ids::FOG_BANK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fog Bank: Defender, flying. Prevent all combat damage that would be dealt to and dealt by this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOG_BANK, "Fog Bank", "{1}{U}", &["Wall"], 0, 2)
        .with_keywords(&[Defender, Flying])
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: Some(true),
            to: Some(ObjectFilter::attached_self()),
            from: None,
            to_player: None,
            amount: Default::default(),
        }))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: Some(true),
            to: None,
            from: Some(ObjectFilter::attached_self()),
            to_player: None,
            amount: Default::default(),
        }))
}
