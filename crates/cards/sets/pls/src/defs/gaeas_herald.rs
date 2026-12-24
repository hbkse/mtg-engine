use crate::ids::GAEAS_HERALD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Gaea's Herald: Creature spells can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GAEAS_HERALD, "Gaea's Herald", "{1}{G}", &["Elf"], 1, 1).with_ability(
        Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().with_type(CardType::Creature),
        )),
    )
}
