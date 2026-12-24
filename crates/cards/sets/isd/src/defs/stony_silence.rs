use crate::ids::STONY_SILENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Stony Silence: Activated abilities of artifacts can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STONY_SILENCE, "Stony Silence", "{1}{W}").with_ability(
        Ability::Static(StaticAbility::cant_be_activated(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )),
    )
}
