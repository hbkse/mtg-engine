use crate::helpers::*;
use crate::ids::DEPOPULATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Depopulate: Each player who controls a multicolored creature draws a card. Then destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEPOPULATE, "Depopulate", "{2}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::creature()
                                .multicolored()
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
