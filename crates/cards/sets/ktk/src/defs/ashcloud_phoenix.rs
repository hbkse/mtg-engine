use crate::ids::ASHCLOUD_PHOENIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mechanics::face_down::FaceDown;

// Ashcloud Phoenix: Flying
// When this creature dies, return it to the battlefield face down under your control.
// Morph {4}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, it deals 2 damage to each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHCLOUD_PHOENIX,
        "Ashcloud Phoenix",
        "{2}{R}{R}",
        &["Phoenix"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::PutOntoBattlefieldFaceDown {
                what: Objects::This,
                face_down: FaceDown::Morph,
                under: Some(PlayerRef::Controller),
                tapped: false,
            },
        )
        .with_text(
            "When this creature dies, return it to the battlefield face down under your control.",
        ),
    )
    .with_ability(Ability::morph("{4}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachPlayer),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("When this creature is turned face up, it deals 2 damage to each player."),
    )
}
