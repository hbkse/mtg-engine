use crate::helpers::*;
use crate::ids::TOWER_DEFENSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Tower Defense: Creatures you control get +0/+5 and gain reach until end of turn.
pub fn card() -> CardDefinition {
    let mine = || Objects::Matching(creatures_you_control());
    CardDefinition::instant(TOWER_DEFENSE, "Tower Defense", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: mine(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(5),
            },
            Effect::gain_keyword(mine(), Keyword::Reach),
        ]),
    )
}
