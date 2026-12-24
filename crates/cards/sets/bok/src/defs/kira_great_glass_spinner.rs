use crate::helpers::*;
use crate::ids::KIRA_GREAT_GLASS_SPINNER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::target::ObjectFilter;

// Kira, Great Glass-Spinner: Flying
// Creatures you control have "Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability."
pub fn card() -> CardDefinition {
    CardDefinition::creature(KIRA_GREAT_GLASS_SPINNER, "Kira, Great Glass-Spinner", "{1}{U}{U}", &["Spirit"], 2, 2)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: creatures_you_control(), ability: Box::new(Ability::triggered(
    Trigger::On(EventFilter::new(EventKind::Targeted).object(ObjectFilter::attached_self()).by(Who::Any).with(EventPredicate::NthAboutObject(1))), vec![], Effect::counter(Objects::Triggering))
    .with_text("Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability.")) }))
}
