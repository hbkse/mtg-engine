use crate::ids::ASHIOK_SCULPTOR_OF_FEARS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashiok, Sculptor of Fears: +2: Draw a card. Each player mills two cards.
// −5: Put target creature card from a graveyard onto the battlefield under your control.
// −11: Gain control of all creatures target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ASHIOK_SCULPTOR_OF_FEARS,
        "Ashiok, Sculptor of Fears",
        "{4}{U}{B}",
        "Ashiok",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(2),
                    }),
                },
            ]),
        )
        .with_text("+2: Draw a card. Each player mills two cards."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("−5: Put target creature card from a graveyard onto the battlefield under your control."),
    )
    .with_ability(
        Ability::loyalty(
            -11,
            vec![TargetSpec::opponent()],
            Effect::GainControl {
                what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text("−11: Gain control of all creatures target opponent controls."),
    )
}
