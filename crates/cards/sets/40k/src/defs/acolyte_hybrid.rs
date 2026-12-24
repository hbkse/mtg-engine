use crate::helpers::*;
use crate::ids::ACOLYTE_HYBRID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Acolyte Hybrid: Heavy Rock Cutter — Whenever this creature attacks, destroy up to one target artifact. If an artifact is destroyed this way, its controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACOLYTE_HYBRID,
        "Acolyte Hybrid",
        "{2}{R}",
        &["Tyranid", "Human"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .optional(),
            ],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)).named("destroyed"),
                // Rule 701.8a: only if it was destroyed, judged as it last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("destroyed"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Artifact),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::ControllerOfTarget(0),
                        count: Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("Heavy Rock Cutter — Whenever this creature attacks, destroy up to one target artifact. If an artifact is destroyed this way, its controller draws a card."),
    )
}
