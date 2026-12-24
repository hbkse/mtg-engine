use crate::helpers::*;
use crate::ids::SUNPETAL_GROVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Sunpetal Grove: This land enters tapped unless you control a Forest or a Plains.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNPETAL_GROVE, "Sunpetal Grove")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Forest")
                .subtype("Plains"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White]))
}
