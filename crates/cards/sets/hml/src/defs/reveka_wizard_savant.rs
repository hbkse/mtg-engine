use crate::ids::REVEKA_WIZARD_SAVANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Reveka, Wizard Savant: {T}: Reveka deals 2 damage to any target and doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REVEKA_WIZARD_SAVANT,"Reveka, Wizard Savant","{2}{U}{U}",&["Dwarf","Wizard"],0,1).legendary()
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::any_target()], Effect::seq(vec![Effect::damage(2, 0), Effect::doesnt_untap_during_next_untap_step(Objects::This, Some(PlayerRef::Controller))])).with_text("{T}: Reveka deals 2 damage to any target and doesn't untap during your next untap step."))
}
