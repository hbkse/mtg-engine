use crate::ids::TEL_JILAD_WOLF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Tel-Jilad Wolf: Whenever this creature becomes blocked by an artifact creature, this creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEL_JILAD_WOLF, "Tel-Jilad Wolf", "{2}{G}", &["Wolf"], 2, 2)
.with_ability(Ability::triggered(Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: true, by: Some(ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact]))) }, vec![], Effect::pump_self(3, 3)).with_text("Whenever this creature becomes blocked by an artifact creature, this creature gets +3/+3 until end of turn."))
}
