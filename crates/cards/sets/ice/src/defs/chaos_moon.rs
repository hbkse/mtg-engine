use crate::ids::CHAOS_MOON;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::{DelayedAt, TapsForMana};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Chaos Moon: At the beginning of each upkeep, count the number of permanents. If the number is odd, until end of turn, red creatures get +1/+1 and whenever a player taps a Mountain for mana, that player adds an additional {R}. If the number is even, until end of turn, red creatures get -1/-1 and if a player taps a Mountain for mana, that Mountain produces colorless mana instead of any other type.
pub fn card() -> CardDefinition {
    let mountain = || ObjectFilter::permanent().subtype("Mountain");
    // Rule 611.2c: the creatures that are red as it resolves.
    let red_creatures_get = |n: i32| Effect::Pump {
        what: Objects::Matching(ObjectFilter::creature().color(Color::Red)),
        power: Amount::Fixed(n),
        toughness: Amount::Fixed(n),
    };
    CardDefinition::enchantment(CHAOS_MOON, "Chaos Moon", "{3}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::if_else(
                Condition::AmountIsOdd(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent()),
                    what: Aggregate::Count,
                }),
                Effect::seq(vec![
                    red_creatures_get(1),
                    // Rule 603.7b.
                    Effect::Delayed {
                        at: DelayedAt::TapsForManaThisTurn(TapsForMana {
                            who: Who::Any,
                            what: mountain(),
                        }),
                        effect: Box::new(Effect::ForEachPlayer {
                            players: PlayerRef::Triggering,
                            effect: Box::new(Effect::add_mana(ManaType::Red)),
                        }),
                        targets: vec![],
                        this_turn: true,
                    },
                ]),
                Effect::seq(vec![
                    red_creatures_get(-1),
                    // Rule 106.12b.
                    Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                        event: ProposedEvent::tapped_for_mana(mountain()),
                        instead: Instead::ProducesType {
                            options: vec![ManaType::Colorless],
                            amount: None,
                        },
                    })]),
                ]),
            ),
        )
        .with_text("At the beginning of each upkeep, count the number of permanents. If the number is odd, until end of turn, red creatures get +1/+1 and whenever a player taps a Mountain for mana, that player adds an additional {R}. If the number is even, until end of turn, red creatures get -1/-1 and if a player taps a Mountain for mana, that Mountain produces colorless mana instead of any other type."),
    )
}
