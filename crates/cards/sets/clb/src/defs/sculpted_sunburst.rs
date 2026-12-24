use crate::helpers::*;
use crate::ids::SCULPTED_SUNBURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Sculpted Sunburst: Choose a creature you control, then each opponent chooses a creature they control with equal or lesser power. If you chose a creature this way, exile each creature not chosen by any player this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCULPTED_SUNBURST, "Sculpted Sunburst", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                .named("yours"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("yours"),
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(
                            Effect::choose_objects(
                                PlayerRef::ThatPlayer,
                                ObjectFilter::creature()
                                    .controlled_by_that_player()
                                    .max_power_amount(Amount::Quantity {
                                        of: Objects::named("yours"),
                                        what: Quantity::Power,
                                    }),
                                1,
                            )
                            .joining("theirs"),
                        ),
                    },
                    Effect::exile(Objects::Matching(
                        ObjectFilter::creature()
                            .other_than(Objects::named("yours"))
                            .other_than(Objects::named("theirs")),
                    )),
                ]),
            ),
        ]),
    )
}
