use crate::ids::BARTEL_RUNEAXE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bartel Runeaxe: Vigilance
// Bartel Runeaxe can't be the target of Aura spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARTEL_RUNEAXE,
        "Bartel Runeaxe",
        "{3}{B}{R}{G}",
        &["Giant", "Warrior"],
        6,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: Some(ObjectFilter::spell().subtype("Aura")),
        abilities: None,
    }))
}
