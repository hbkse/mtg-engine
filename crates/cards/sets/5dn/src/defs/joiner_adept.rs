use crate::helpers::*;
use crate::ids::JOINER_ADEPT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::target::ObjectFilter;

// Joiner Adept: Lands you control have "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOINER_ADEPT,
        "Joiner Adept",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().with_type(Land).you_control(),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
}
