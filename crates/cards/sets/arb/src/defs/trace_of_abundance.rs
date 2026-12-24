use crate::helpers::*;
use crate::ids::TRACE_OF_ABUNDANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Trace of Abundance: Enchant land
// Enchanted land has shroud. (It can't be the target of spells or abilities.)
// Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TRACE_OF_ABUNDANCE,
        "Trace of Abundance",
        "{R/W}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
    .with_ability(additional_mana_of_any_color())
}
