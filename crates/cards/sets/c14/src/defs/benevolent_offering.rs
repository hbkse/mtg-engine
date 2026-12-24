use crate::helpers::*;
use crate::ids::BENEVOLENT_OFFERING;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Benevolent Offering: Choose an opponent. You and that player each create three 1/1 white Spirit creature tokens with flying.
// Choose an opponent. You gain 2 life for each creature you control and that player gains 2 life for each creature they control.
pub fn card() -> CardDefinition {
    // Two players: each "choose an opponent" has one to choose.
    CardDefinition::instant(BENEVOLENT_OFFERING, "Benevolent Offering", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("c14", token_ids::SPIRIT_1_1_WHITE_FLYING),
                    Amount::Fixed(3),
                )),
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::GainLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::Scaled(
                        Box::new(count(ObjectFilter::creature().controlled_by_that_player())),
                        2,
                    ),
                }),
            },
        ]),
    )
}
