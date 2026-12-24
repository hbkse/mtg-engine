use crate::helpers::*;
use crate::ids::PARTY_DUDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Party Dude: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, each player creates a Food token.
// {1}{G}: Level 2
// Whenever an artifact an opponent controls is put into a graveyard from the battlefield, draw a card.
// {4}{G}: Level 3
// Whenever one or more of your opponents are attacked, up to one target attacking creature gets +X/+X until end of turn, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::class(PARTY_DUDE, "Party Dude", "{G}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::CreateTokens {
                        player: PlayerRef::ThatPlayer,
                        token: Box::new(token("tmt", token_ids::FOOD)),
                        count: 1.into(),
                        tapped: false,
                        counters: vec![],
                        attached_to: None,
                    }),
                },
            )
            .with_text("When this Class enters, each player creates a Food token."),
        )
        .class_level(
            2,
            "{1}{G}",
            vec![Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .opponent_controls(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever an artifact an opponent controls is put into a graveyard from the battlefield, draw a card.")],
        )
        .class_level(
            3,
            "{4}{G}",
            vec![Ability::triggered(
                // Rule 603.2c: once for one declaration, however many
                // opponents are attacked.
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked).object(
                        ObjectFilter::creature().attacking_player(ControllerFilter::Opponent),
                    ),
                ),
                vec![TargetSpec::object(ObjectFilter::creature().attacking()).optional()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: count(ObjectFilter::card_in_hand().you_control()),
                    toughness: count(ObjectFilter::card_in_hand().you_control()),
                },
            )
            .with_text("Whenever one or more of your opponents are attacked, up to one target attacking creature gets +X/+X until end of turn, where X is the number of cards in your hand.")],
        )
}
