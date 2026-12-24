use crate::ids::ICEFEATHER_AVEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icefeather Aven: Flying
// Morph {1}{G}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, you may return another target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICEFEATHER_AVEN,
        "Icefeather Aven",
        "{G}{U}",
        &["Bird", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::morph("{1}{G}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature is turned face up, you may return another target creature to its owner's hand."),
    )
}
