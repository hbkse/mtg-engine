use crate::ids::EXPLOSION_OF_RICHES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Explosion of Riches: Draw a card, then each other player may draw a card. Whenever a card is drawn this way, Explosion of Riches deals 5 damage to target opponent chosen at random from among your opponents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLOSION_OF_RICHES, "Explosion of Riches", "{5}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1).named("drawn"),
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(
                        Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: Amount::Fixed(1),
                        }
                        .joining("drawn"),
                    ),
                }),
            },
            // Rule 603.12: a reflexive trigger for each card drawn this way.
            Effect::Repeat {
                times: Amount::named("drawn"),
                effect: Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::opponent().at_random()],
                    effect: Box::new(Effect::damage(5, 0)),
                }),
            },
        ]),
    )
}
