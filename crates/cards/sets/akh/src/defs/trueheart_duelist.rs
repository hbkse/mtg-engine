use crate::ids::TRUEHEART_DUELIST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Trueheart Duelist: This creature can block an additional creature each combat.
// Embalm {2}{W} ({2}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Human Warrior with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUEHEART_DUELIST,
        "Trueheart Duelist",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
    .with_ability(Ability::embalm("{2}{W}"))
}
