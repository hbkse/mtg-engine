use crate::ids::ORDER_OF_SACRED_DUSK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Order of Sacred Dusk: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying, lifelink, haste
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Other Vampires you control have exalted.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_SACRED_DUSK,
        "Order of Sacred Dusk",
        "{6}{W}{B}",
        &["Vampire", "Knight"],
        5,
        5,
    )
    .with_keywords(&[Convoke, Flying, Lifelink, Haste])
    .with_ability(Ability::exalted())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .subtype("Vampire")
            .you_control()
            .other(),
        ability: Box::new(Ability::exalted()),
    }))
}
