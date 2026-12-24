use crate::ids::LEONIN_ICONOCLAST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Leonin Iconoclast: Heroic — Whenever you cast a spell that targets this creature, destroy target enchantment creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_ICONOCLAST,
        "Leonin Iconoclast",
        "{3}{W}",
        &["Cat", "Monk"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .with(Predicate::Type(vec![CardType::Enchantment]))
                    .opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, destroy target enchantment creature an opponent controls."),
    )
}
