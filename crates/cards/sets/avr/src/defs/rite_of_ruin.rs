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
            order(A, C, L).worded("Artifacts, then creatures, then lands"),
            order(A, L, C).worded("Artifacts, then lands, then creatures"),
            order(C, A, L).worded("Creatures, then artifacts, then lands"),
            order(C, L, A).worded("Creatures, then lands, then artifacts"),
            order(L, A, C).worded("Lands, then artifacts, then creatures"),
            order(L, C, A).worded("Lands, then creatures, then artifacts"),
        ]),
    )
}
