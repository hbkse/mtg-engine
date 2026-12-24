use crate::ids::SHIMMERING_GLASSKITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::target::ObjectFilter;

// Shimmering Glasskite: Flying
// Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIMMERING_GLASSKITE, "Shimmering Glasskite", "{3}{U}", &["Spirit"], 2, 3)
.with_keywords(&[Keyword::Flying])
.with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .by(Who::Any)
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            Effect::counter(Objects::Triggering),
        )
        .with_text("Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability."),
    )
}
