use crate::helpers::permanent_card;
use crate::ids::DIAMOND_WEAPON;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Diamond Weapon: This spell costs {1} less to cast for each permanent card in your graveyard.
// Reach
// Immune — Prevent all combat damage that would be dealt to Diamond Weapon.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIAMOND_WEAPON,
        "Diamond Weapon",
        "{7}{G}{G}",
        &["Elemental"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(permanent_card(FilterZone::Graveyard).you_own()),
        condition: None,
    })
    .with_keywords(&[Reach])
    // Rule 615.1a: a prevention effect for combat damage to this creature.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: Some(true),
        to: Some(ObjectFilter::attached_self()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
}
