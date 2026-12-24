use crate::ids::ILLUSIONARY_PRESENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Illusionary Presence: Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of your upkeep, choose a land type. This creature gains landwalk of the chosen type until end of turn. (It can't be blocked as long as defending player controls a land of that type.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ILLUSIONARY_PRESENCE,"Illusionary Presence","{1}{U}{U}",&["Illusion"],2,2)
.with_ability(Ability::cumulative_upkeep("{U}"))
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![Effect::ChooseLandType, Effect::gain_ability(Objects::This, Ability::landwalk(ObjectFilter::permanent().with_type(CardType::Land).chosen_type()))])).with_text("At the beginning of your upkeep, choose a land type. This creature gains landwalk of the chosen type until end of turn."))
}
