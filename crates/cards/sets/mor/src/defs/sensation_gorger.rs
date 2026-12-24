use crate::helpers::*;
use crate::ids::SENSATION_GORGER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sensation Gorger: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each player discards their hand, then draws four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SENSATION_GORGER, "Sensation Gorger", "{1}{R}{R}", &["Goblin", "Shaman"], 2, 2)
        .with_ability(kinship(
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(4),
                },
            ]),
            "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, each player discards their hand, then draws four cards.",
        ))
}
