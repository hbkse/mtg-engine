use crate::ids::NOXIOUS_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Noxious Gearhulk: Menace
// When this creature enters, you may destroy another target creature. If a creature is destroyed this way, you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOXIOUS_GEARHULK,
        "Noxious Gearhulk",
        "{4}{B}{B}",
        &["Construct"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    // Rule 701.8a: only if it was destroyed, wherever it went.
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::Destroyed)
                            .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
                            window: Window::ThisResolution,
                        },
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            // Its toughness as it last existed (608.2h).
                            amount: Amount::Quantity {
                                of: Objects::Target(0),
                                what: Quantity::Toughness,
                            },
                        },
                    ),
                ])),
            },
        )
        .with_text("When this creature enters, you may destroy another target creature. If a creature is destroyed this way, you gain life equal to its toughness."),
    )
}
