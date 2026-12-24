use crate::ids::DRAGONS_EYE_SAVANTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Dragon's Eye Savants: Morph—Reveal a blue card in your hand. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, look at target opponent's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONS_EYE_SAVANTS,
        "Dragon's Eye Savants",
        "{1}{U}",
        &["Human", "Wizard"],
        0,
        6,
    )
    // Rules 702.37a, 701.20a.
    .with_ability(Ability::morph_reveal(
        ObjectFilter::card_in_hand().color(Color::Blue),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::opponent()],
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
        )
        .with_text("When this creature is turned face up, look at target opponent's hand."),
    )
}
