use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_WHEEL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Magus of the Wheel: {1}{R}, {T}, Sacrifice this creature: Each player discards their hand, then draws seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGUS_OF_THE_WHEEL, "Magus of the Wheel", "{2}{R}", &["Human", "Wizard"], 3, 3).with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(7),
                },
            ]),
        )
        .with_text("{1}{R}, {T}, Sacrifice this creature: Each player discards their hand, then draws seven cards."),
    )
}
