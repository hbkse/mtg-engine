use crate::ids::MOX_RUBY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Red;

// Mox Ruby: {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOX_RUBY, "Mox Ruby", "{0}").with_ability(Ability::tap_for_mana(Red))
}
