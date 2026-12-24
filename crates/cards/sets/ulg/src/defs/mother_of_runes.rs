use crate::ids::MOTHER_OF_RUNES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Mother of Runes: {T}: Target creature you control gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOTHER_OF_RUNES, "Mother of Runes", "{W}", &["Human", "Cleric"], 1, 1)
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().you_control())], Effect::seq(vec![Effect::ChooseColor, Effect::gain_ability(Objects::Target(0), Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()))])).with_text("{T}: Target creature you control gains protection from the color of your choice until end of turn."))
}
