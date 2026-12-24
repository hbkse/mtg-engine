use crate::ids::MISSY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Missy: Whenever another nonartifact creature dies, return it to the battlefield under your control face down and tapped. It's a 2/2 Cyberman artifact creature.
// At the beginning of your end step, each opponent faces a villainous choice — Each artifact creature you control deals 1 damage to that opponent, or you draw a card and chaos ensues.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISSY,
        "Missy",
        "{3}{U}{B}{R}",
        &["Time Lord", "Rogue"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::dies(
                ObjectFilter::creature()
                    .not_type(CardType::Artifact)
                    .other(),
            )),
            vec![],
            // Rule 708.2.
            Effect::PutOntoBattlefieldFaceDown {
                what: Objects::Triggering,
                face_down: FaceDown::stated_artifact(2, 2, Some("Cyberman")),
                under: None,
                tapped: true,
            },
        )
        .with_text("Whenever another nonartifact creature dies, return it to the battlefield under your control face down and tapped. It's a 2/2 Cyberman artifact creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::faces_villainous_choice(
                PlayerRef::EachOpponent,
                [
                    (
                        "Each artifact creature you control deals 1 damage to that opponent",
                        Effect::DealDamage {
                            from: Objects::Matching(
                                ObjectFilter::creature()
                                    .with(Predicate::Type(vec![CardType::Artifact]))
                                    .you_control(),
                            ),
                            to: DamageTo::Players(PlayerRef::ThatPlayer),
                            amount: Amount::Fixed(1),
                        },
                    ),
                    // Rule 311.7: chaos ensues only on a plane, in the
                    // Planechase variant (901): here it's nothing.
                    ("You draw a card and chaos ensues", Effect::draw(1)),
                ],
            ),
        )
        .with_text("At the beginning of your end step, each opponent faces a villainous choice — Each artifact creature you control deals 1 damage to that opponent, or you draw a card and chaos ensues."),
    )
}
