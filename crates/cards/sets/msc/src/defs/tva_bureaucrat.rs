use crate::helpers::*;
use crate::ids::TVA_BUREAUCRAT;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// TVA Bureaucrat: Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TVA_BUREAUCRAT, "TVA Bureaucrat", "{1}{U}", &["Human", "Advisor"], 1, 3)
.with_ability(Ability::triggered(Trigger::you_cast(noncreature_spell()), vec![], Effect::seq(vec![
    Effect::pump_self(1, 0),
    Effect::restrict(Objects::This, Restriction::CantBeBlocked),
])).with_text("Whenever you cast a noncreature spell, this creature gets +1/+0 until end of turn and can't be blocked this turn."))
}
