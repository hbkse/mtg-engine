use crate::helpers::*;
use crate::ids::ROOT_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Root Spider: Whenever this creature blocks, it gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOT_SPIDER,"Root Spider","{3}{G}",&["Spider"],2,2)
.with_ability(Ability::triggered(Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None }, vec![], pump_and_grant(Objects::This, 1, 0, Keyword::FirstStrike)).with_text("Whenever this creature blocks, it gets +1/+0 and gains first strike until end of turn."))
}
