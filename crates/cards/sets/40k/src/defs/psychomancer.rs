use crate::helpers::*;
use crate::ids::PSYCHOMANCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Psychomancer: Flying
// Harbinger of Despair — Whenever this creature or another nontoken artifact you control is put into a graveyard from the battlefield or is put into exile from the battlefield, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    // Judged as it last existed on the battlefield (rule 603.10a).
    let artifact = || {
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .token(false)
                .you_control()
                .other(),
        ])
    };
    CardDefinition::creature(
        PSYCHOMANCER,
        "Psychomancer",
        "{1}{B}",
        &["Necron", "Wizard"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(EventFilter::leaves_battlefield(artifact()).to(FilterZone::Graveyard)),
                Trigger::On(EventFilter::leaves_battlefield(artifact()).to(FilterZone::Exile)),
            ]),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        )
        .with_text("Harbinger of Despair — Whenever this creature or another nontoken artifact you control is put into a graveyard from the battlefield or is put into exile from the battlefield, target opponent loses 1 life and you gain 1 life."),
    )
}
