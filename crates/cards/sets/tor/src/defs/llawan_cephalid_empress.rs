use crate::helpers::*;
use crate::ids::LLAWAN_CEPHALID_EMPRESS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Llawan, Cephalid Empress: When Llawan enters, return all blue creatures your opponents control to their owners' hands.
// Your opponents can't cast blue creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LLAWAN_CEPHALID_EMPRESS, "Llawan, Cephalid Empress", "{3}{U}", &["Octopus", "Noble"], 2, 3)
    .legendary()
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::ReturnToHand(Objects::Matching(opponents_creature().color(Color::Blue)))).with_text("When Llawan enters, return all blue creatures your opponents control to their owners' hands."))
    .with_ability(Ability::Static(StaticAbility::CantCast { spells: ObjectFilter::spell().with_type(CardType::Creature).color(Color::Blue), casters: Who::Opponent }))
}
