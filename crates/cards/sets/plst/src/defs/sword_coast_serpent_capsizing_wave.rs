use crate::helpers::*;
use crate::ids::SWORD_COAST_SERPENT_CAPSIZING_WAVE;
use mtg_engine_core::ability::{Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sword Coast Serpent: This creature can't be blocked as long as you've cast a noncreature spell this turn.
// // Capsizing Wave: Return target creature to its owner's hand. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWORD_COAST_SERPENT_CAPSIZING_WAVE,
        "Sword Coast Serpent",
        "{5}{U}{U}",
        &["Serpent", "Dragon"],
        6,
        6,
    )
    .with_ability(self_static(
        Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_adventure(
        CardDefinition::instant(
            SWORD_COAST_SERPENT_CAPSIZING_WAVE,
            "Capsizing Wave",
            "{1}{U}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
