use crate::ids::TERRA_ETERNAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Terra Eternal: All lands have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TERRA_ETERNAL, "Terra Eternal", "{2}{W}").with_ability(
        Ability::grant(
            ObjectFilter::permanent().with_type(CardType::Land),
            Keyword::Indestructible,
        ),
    )
}
