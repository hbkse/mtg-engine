use crate::ids::FIENDSLAYER_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color::{Black, Red};
use mtg_engine_core::target::ObjectFilter;

// Fiendslayer Paladin: First strike (This creature deals combat damage before creatures without first strike.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// This creature can't be the target of black or red spells your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIENDSLAYER_PALADIN,
        "Fiendslayer Paladin",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(
            ObjectFilter::spell()
                .color(Black)
                .color(Red)
                .opponent_controls(),
        ),
        abilities: None,
    }))
}
