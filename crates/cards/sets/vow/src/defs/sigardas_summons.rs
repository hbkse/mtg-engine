use crate::helpers::*;
use crate::ids::SIGARDAS_SUMMONS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

use mtg_engine_core::effect::CharacteristicChanges;
// Sigarda's Summons: Creatures you control with +1/+1 counters on them have base power and toughness 4/4, have flying, and are Angels in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SIGARDAS_SUMMONS, "Sigarda's Summons", "{4}{W}{W}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            changes: CharacteristicChanges {
                set_base_pt: Some((4, 4)),
                add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                add_subtypes: strings(&["Angel"]),
                ..Default::default()
            },
        }),
    )
}
