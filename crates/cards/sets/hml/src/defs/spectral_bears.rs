use crate::helpers::*;
use crate::ids::SPECTRAL_BEARS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Spectral Bears: Whenever this creature attacks, if defending player controls no black nontoken permanents, it doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPECTRAL_BEARS,"Spectral Bears","{1}{G}",&["Bear","Spirit"],3,3)
.with_ability(
// Rule 611.2a: "your next untap step".
Ability::triggered_if(Trigger::this_attacks(), Condition::Not(Box::new(one_exists(ObjectFilter::permanent().color(Color::Black).token(false).controlled_by(ControllerFilter::DefendingPlayer)))), vec![], Effect::doesnt_untap_during_next_untap_step(Objects::This, Some(PlayerRef::Controller))).with_text("Whenever this creature attacks, if defending player controls no black nontoken permanents, it doesn't untap during your next untap step."))
}
