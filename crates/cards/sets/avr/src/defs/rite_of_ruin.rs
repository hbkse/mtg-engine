use crate::ids::RITE_OF_RUIN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rite of Ruin: Choose an order for artifacts, creatures, and lands. Each player sacrifices one permanent of their choice of the first type, sacrifices two of their choice of the second type, then sacrifices three of their choice of the third type.
pub fn card() -> CardDefinition {
    let kind = |t: CardType| ObjectFilter::permanent().with_type(t);
    let order = |a: CardType, b: CardType, c: CardType| {
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: kind(a).controlled_by(ControllerFilter::ThatPlayer),
                count: Amount::Fixed(1),
            },
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: kind(b).controlled_by(ControllerFilter::ThatPlayer),
                count: Amount::Fixed(2),
            },
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: kind(c).controlled_by(ControllerFilter::ThatPlayer),
                count: Amount::Fixed(3),
            },
        ])
    };
    use CardType::{Artifact as A, Creature as C, Land as L};
    CardDefinition::sorcery(RITE_OF_RUIN, "Rite of Ruin", "{5}{R}{R}").spell(
        vec![],
        Effect::ChoiceOf(vec![
            order(A, C, L),
            order(A, L, C),
            order(C, A, L),
            order(C, L, A),
            order(L, A, C),
            order(L, C, A),
        ]),
    )
}
