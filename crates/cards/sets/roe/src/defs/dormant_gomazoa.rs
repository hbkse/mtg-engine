use crate::ids::DORMANT_GOMAZOA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::target::*;

// Dormant Gomazoa: Flying
// This creature enters tapped.
// This creature doesn't untap during your untap step.
// Whenever you become the target of a spell, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DORMANT_GOMAZOA,
        "Dormant Gomazoa",
        "{1}{U}{U}",
        &["Jellyfish"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .with(EventPredicate::TargetPlayer(Who::You))
                    .by(Who::Any)
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you become the target of a spell, you may untap this creature."),
    )
}
