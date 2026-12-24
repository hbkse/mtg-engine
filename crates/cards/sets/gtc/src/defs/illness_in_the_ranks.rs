use crate::ids::ILLNESS_IN_THE_RANKS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Illness in the Ranks: Creature tokens get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ILLNESS_IN_THE_RANKS, "Illness in the Ranks", "{B}").with_ability(
        Ability::anthem(ObjectFilter::creature().token(true), -1, -1),
    )
}
