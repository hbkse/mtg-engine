use crate::ids::ILLUMINATOR_VIRTUOSO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Illuminator Virtuoso: Double strike
// Whenever this creature becomes the target of a spell you control, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUMINATOR_VIRTUOSO,
        "Illuminator Virtuoso",
        "{1}{W}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::TargetedByAbility(false))
                    .with(EventPredicate::Player(Who::You)),
            ),
            vec![],
            Effect::connive(),
        )
        .with_text(
            "Whenever this creature becomes the target of a spell you control, it connives.",
        ),
    )
}
