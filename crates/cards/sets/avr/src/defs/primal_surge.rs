use crate::ids::PRIMAL_SURGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Primal Surge: Exile the top card of your library. If it's a permanent card, you may put it onto the battlefield. If you do, repeat this process.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRIMAL_SURGE, "Primal Surge", "{8}{G}{G}").spell(
        vec![],
        Effect::RepeatWhile {
            effect: Box::new(Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .not_type(CardType::Instant)
                            .not_type(CardType::Sorcery),
                    },
                    Effect::Optional {
                        effect: Box::new(
                            Effect::put_onto_battlefield(Objects::named("exiled")).named("entered"),
                        ),
                    },
                ),
            ])),
            // "If you do": the card is now on the battlefield.
            condition: Condition::Matches {
                what: Objects::named("entered"),
                filter: ObjectFilter::permanent(),
            },
        },
    )
}
