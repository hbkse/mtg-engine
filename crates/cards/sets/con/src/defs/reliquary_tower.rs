use crate::ids::RELIQUARY_TOWER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Reliquary Tower: You have no maximum hand size.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(RELIQUARY_TOWER, "Reliquary Tower")
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
