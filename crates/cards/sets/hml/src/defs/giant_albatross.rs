use crate::helpers::ice_age::may_pay;
use crate::helpers::*;
use crate::ids::GIANT_ALBATROSS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Giant Albatross: Flying
// When this creature dies, you may pay {1}{U}. If you do, for each creature that dealt damage to this creature this turn, destroy that creature unless its controller pays 2 life. A creature destroyed this way can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_ALBATROSS,"Giant Albatross","{1}{U}",&["Bird"],1,1)
.with_keywords(&[Keyword::Flying])
.with_ability(
// Rules 400.7 / 603.10a: the creatures that damaged it as it last existed.
Ability::triggered(Trigger::this_dies(), vec![], may_pay("{1}{U}", Effect::ForEachObject { what: Objects::Matching(ObjectFilter::creature().events_this_turn(EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()), EventRole::Source)), effect: Box::new(Effect::PayOrElse { payer: PlayerRef::ItsController, cost: ResolutionCost::Life { amount: Amount::Fixed(2) }, then: None, otherwise: Some(Box::new(Effect::destroy_no_regeneration(Objects::Affected))) }) })).with_text("When this creature dies, you may pay {1}{U}. If you do, for each creature that dealt damage to this creature this turn, destroy that creature unless its controller pays 2 life. A creature destroyed this way can't be regenerated."))
}
