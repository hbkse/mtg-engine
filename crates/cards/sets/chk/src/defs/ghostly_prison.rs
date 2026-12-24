use crate::ids::GHOSTLY_PRISON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Ghostly Prison: Creatures can't attack you unless their controller pays {2} for each creature they control that's attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GHOSTLY_PRISON, "Ghostly Prison", "{2}{W}").with_ability(
        Ability::Static(StaticAbility::cost_to_attack(
            ObjectFilter::creature(),
            Who::You,
            ManaCost::parse("{2}").unwrap(),
        )),
    )
}
