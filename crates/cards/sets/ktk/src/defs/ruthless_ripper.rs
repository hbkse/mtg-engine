use crate::ids::RUTHLESS_RIPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Ruthless Ripper: Deathtouch
// Morph—Reveal a black card in your hand. (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, target player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUTHLESS_RIPPER,
        "Ruthless Ripper",
        "{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    // Rules 702.37a, 701.20a.
    .with_ability(Ability::morph_reveal(
        ObjectFilter::card_in_hand().color(Color::Black),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("When this creature is turned face up, target player loses 2 life."),
    )
}
