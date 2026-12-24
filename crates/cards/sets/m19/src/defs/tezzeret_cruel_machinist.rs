use crate::ids::TEZZERET_CRUEL_MACHINIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, CharacteristicChanges, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tezzeret, Cruel Machinist: +1: Draw a card.
// 0: Until your next turn, target artifact you control becomes a 5/5 creature in addition to its other types.
// −7: Put any number of cards from your hand onto the battlefield face down. They're 5/5 artifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEZZERET_CRUEL_MACHINIST,
        "Tezzeret, Cruel Machinist",
        "{4}{U}{U}",
        "Tezzeret",
        4,
    )
    .legendary()
    .with_ability(Ability::loyalty(1, vec![], Effect::draw(1)).with_text("+1: Draw a card."))
    .with_ability(
        Ability::loyalty(
            0,
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::UntilYourNextTurn(Box::new(Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((5, 5)),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            })),
        )
        .with_text("0: Until your next turn, target artifact you control becomes a 5/5 creature in addition to its other types."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            // Rule 708.2: the effect lists their face-down characteristics.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand(),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::BattlefieldFaceDown(FaceDown::Stated {
                    power: 5,
                    toughness: 5,
                    artifact: true,
                    subtype: None,
                }),
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("−7: Put any number of cards from your hand onto the battlefield face down. They're 5/5 artifact creatures."),
    )
}
