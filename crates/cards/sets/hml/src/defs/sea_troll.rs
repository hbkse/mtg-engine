use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::SEA_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sea Troll: {U}: Regenerate this creature. Activate only if this creature blocked or was blocked by a blue creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEA_TROLL,"Sea Troll","{2}{U}",&["Troll"],2,1)
.with_ability(only_if(Ability::activated(vec![mana("{U}")], vec![], Effect::regenerate(Objects::This)), Condition::Matches { what: Objects::This, filter: ObjectFilter::creature().blocked_or_blocked_by_this_turn(ObjectFilter::creature().color(Color::Blue)) }).with_text("{U}: Regenerate this creature. Activate only if this creature blocked or was blocked by a blue creature this turn."))
}
