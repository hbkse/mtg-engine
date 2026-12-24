use crate::helpers::*;
use crate::ids::CLOCKWORK_CONDOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Clockwork Condor: Flying
// This creature enters with three +1/+1 counters on it.
// Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOCKWORK_CONDOR, "Clockwork Condor", "{4}", &["Bird"], 0, 0)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
.with_ability(winds_down().with_text("Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat."))
}
