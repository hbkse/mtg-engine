use crate::ids::WOOLLY_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Woolly Spider: Reach (This creature can block creatures with flying.)
// Whenever this creature blocks a creature with flying, this creature gets +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOOLLY_SPIDER,"Woolly Spider","{1}{G}{G}",&["Spider"],2,3)
.with_keywords(&[Keyword::Reach])
.with_ability(Ability::triggered(Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: true, blocked: Some(ObjectFilter::creature().with_keyword(Keyword::Flying)) }, vec![], Effect::pump_self(0, 2)).with_text("Whenever this creature blocks a creature with flying, this creature gets +0/+2 until end of turn."))
}
