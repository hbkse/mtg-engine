use crate::helpers::*;
use crate::ids::INFERNAL_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Infernal Sovereign: Flying, trample
// Skip your draw step.
// Whenever you play a land or cast a spell, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFERNAL_SOVEREIGN,
        "Infernal Sovereign",
        "{4}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::SkipStep {
        who: Who::You,
        step: Step::Draw,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::You)),
                Trigger::casts(Who::You, ObjectFilter::spell()),
            ]),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text(
            "Whenever you play a land or cast a spell, you draw a card and you lose 1 life.",
        ),
    )
}
