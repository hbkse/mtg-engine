use crate::helpers::*;
use crate::ids::DARU_SANCTIFIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Daru Sanctifier: Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARU_SANCTIFIER,
        "Daru Sanctifier",
        "{3}{W}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .with_ability(Ability::morph("{1}{W}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )],
        Effect::Destroy(Objects::Target(0)),
        "When this creature is turned face up, destroy target enchantment.",
    ))
}
