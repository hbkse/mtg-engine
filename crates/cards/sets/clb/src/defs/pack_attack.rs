use crate::helpers::*;
use crate::ids::PACK_ATTACK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pack Attack: Attacking creatures get +X/+0 until end of turn, where X is the number of players being attacked.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PACK_ATTACK, "Pack Attack", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking()),
                // A planeswalker or battle being attacked isn't a player.
                power: Amount::CountPlayers {
                    players: PlayerRef::EachPlayer,
                    condition: Box::new(one_exists(
                        ObjectFilter::creature().attacking_player(ControllerFilter::ThatPlayer),
                    )),
                },
                toughness: Amount::Fixed(0),
            },
            Effect::draw(1),
        ]),
    )
}
