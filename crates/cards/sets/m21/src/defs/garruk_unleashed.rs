use crate::helpers::*;
use crate::ids::GARRUK_UNLEASHED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Garruk, Unleashed: +1: Up to one target creature gets +3/+3 and gains trample until end of turn.
// −2: Create a 3/3 green Beast creature token. Then if an opponent controls more creatures than you, put a loyalty counter on Garruk.
// −7: You get an emblem with "At the beginning of your end step, you may search your library for a creature card, put it onto the battlefield, then shuffle."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_UNLEASHED,
        "Garruk, Unleashed",
        "{2}{G}{G}",
        "Garruk",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            pump_and_grant(0, 3, 3, Trample),
        )
        .with_text("+1: Up to one target creature gets +3/+3 and gains trample until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("m21", token_ids::BEAST_3_3_GREEN), 1),
                Effect::when(
                    Condition::ForAnyPlayer {
                        players: PlayerRef::EachOpponent,
                        condition: Box::new(Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(count(
                                    ObjectFilter::creature().controlled_by_that_player(),
                                )),
                                Box::new(count(creatures_you_control())),
                            ),
                            n: 1,
                        }),
                    },
                    put_counters(Objects::This, CounterKind::Loyalty, 1),
                ),
            ]),
        )
        .with_text("−2: Create a 3/3 green Beast creature token. Then if an opponent controls more creatures than you, put a loyalty counter on Garruk."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::your_end_step(),
                    vec![],
                    Effect::Optional {
                        effect: Box::new(Effect::Search {
                            shuffle: true,
                            filter: ObjectFilter::card_in_library().with_type(Creature),
                            max: Amount::Fixed(1),
                            together: vec![],
                            destination: CardDestination::Battlefield,
                        }),
                    },
                )
                .with_text("At the beginning of your end step, you may search your library for a creature card, put it onto the battlefield, then shuffle.")],
            },
        )
        .with_text("−7: You get an emblem with \"At the beginning of your end step, you may search your library for a creature card, put it onto the battlefield, then shuffle.\""),
    )
}
