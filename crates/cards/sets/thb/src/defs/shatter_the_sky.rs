use crate::helpers::*;
use crate::ids::SHATTER_THE_SKY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Shatter the Sky: Each player who controls a creature with power 4 or greater draws a card. Then destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHATTER_THE_SKY, "Shatter the Sky", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::creature()
                                .min_power(4)
                                .controlled_by(ControllerFilter::ThatPlayer),
                        ),
                        n: 1,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Fixed(1),
                    },
                )),
            },
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        ]),
    )
}
