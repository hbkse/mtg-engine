use crate::helpers::*;
use crate::ids::WINTER_SKY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Winter Sky: Flip a coin. If you win the flip, Winter Sky deals 1 damage to each creature and each player. If you lose the flip, each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINTER_SKY, "Winter Sky", "{R}").spell(
        vec![],
        Effect::flip_coin(
            Some(Effect::damage(
                1,
                DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
            )),
            Some(Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            }),
        ),
    )
}
