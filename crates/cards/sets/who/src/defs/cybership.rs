use crate::ids::CYBERSHIP;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::ObjectFilter;

// Cybership: Flying
// Whenever this Vehicle deals combat damage to a player, put the top two cards of that player's library onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures.
// Crew 4
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CYBERSHIP, "Cybership", "{6}")
        .with_subtypes(&["Vehicle"])
        .with_pt(8, 8)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                // Rule 708.2.
                Effect::PutOntoBattlefieldFaceDown {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Triggering,
                        count: Box::new(Amount::Fixed(2)),
                    },
                    face_down: FaceDown::stated_artifact(2, 2, Some("Cyberman")),
                    under: None,
                    tapped: false,
                },
            )
            .with_text("Whenever this Vehicle deals combat damage to a player, put the top two cards of that player's library onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures."),
        )
        .with_ability(Ability::crew(4))
}
