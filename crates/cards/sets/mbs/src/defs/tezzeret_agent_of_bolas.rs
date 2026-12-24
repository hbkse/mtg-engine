use crate::helpers::*;
use crate::ids::TEZZERET_AGENT_OF_BOLAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Tezzeret, Agent of Bolas: +1: Look at the top five cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
// −1: Target artifact becomes an artifact creature with base power and toughness 5/5.
// −4: Target player loses X life and you gain X life, where X is twice the number of artifacts you control.
pub fn card() -> CardDefinition {
    let twice_artifacts = || Amount::Scaled(Box::new(artifacts_you_control()), 2);
    CardDefinition::planeswalker(
        TEZZERET_AGENT_OF_BOLAS,
        "Tezzeret, Agent of Bolas",
        "{2}{U}{B}",
        "Tezzeret",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("+1: Look at the top five cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            // Rule 611.2a: no duration, so it lasts indefinitely.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((5, 5)),
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("−1: Target artifact becomes an artifact creature with base power and toughness 5/5."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: twice_artifacts(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: twice_artifacts(),
                },
            ]),
        )
        .with_text("−4: Target player loses X life and you gain X life, where X is twice the number of artifacts you control."),
    )
}
