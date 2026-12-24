use crate::helpers::*;
use crate::ids::MACCREADY_LAMPLIGHT_MAYOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// MacCready, Lamplight Mayor: Whenever a creature you control with power 2 or less attacks, it gains skulk until end of turn. (It can't be blocked by creatures with greater power.)
// Whenever a creature with power 4 or greater attacks you, its controller loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MACCREADY_LAMPLIGHT_MAYOR, "MacCready, Lamplight Mayor", "{W}{B}", &["Human", "Advisor"], 1, 3).legendary().with_ability(Ability::triggered(Trigger::attacks(creatures_you_control().max_power(2)), vec![], Effect::gain_ability(Objects::Triggering, Ability::skulk())).with_text("Whenever a creature you control with power 2 or less attacks, it gains skulk until end of turn.")).with_ability(Ability::triggered(// You, not a planeswalker you control.
Trigger::attacks(ObjectFilter::creature().min_power(4).attacking_player(ControllerFilter::You)), vec![], Effect::seq(vec![lose(2, PlayerRef::ControllerOf(That::Triggering)), Effect::gain_life(2)])).with_text("Whenever a creature with power 4 or greater attacks you, its controller loses 2 life and you gain 2 life."))
}
