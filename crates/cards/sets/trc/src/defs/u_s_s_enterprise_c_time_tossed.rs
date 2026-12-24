use crate::ids::U_S_S_ENTERPRISE_C_TIME_TOSSED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// U.S.S. Enterprise-C, Time-Tossed: When U.S.S. Enterprise-C enters or dies, you may discard your hand. If you do, draw a card for each card discarded this way.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 3+.)
// 3+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(U_S_S_ENTERPRISE_C_TIME_TOSSED, "U.S.S. Enterprise-C, Time-Tossed", "{5}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_pt(6, 6)

        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: None,
                        }
                        .named("discarded"),
                        Effect::DrawCards {
                            player: PlayerRef::Controller,
                            count: Amount::named("discarded"),
                        },
                    ])),
                },
            )
            .with_text("When U.S.S. Enterprise-C enters or dies, you may discard your hand. If you do, draw a card for each card discarded this way."),
        )
        .with_ability(Ability::station())
        .station_symbol(3, vec![Ability::Keyword(Keyword::Flying)], true)
}
