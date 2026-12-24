use crate::ids::SUBLIME_ARCHANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sublime Archangel: Flying
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Other creatures you control have exalted. (If a creature has multiple instances of exalted, each triggers separately.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUBLIME_ARCHANGEL,
        "Sublime Archangel",
        "{2}{W}{W}",
        &["Angel"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::exalted())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().you_control().other(),
        ability: Box::new(Ability::exalted()),
    }))
}
