use crate::helpers::*;
use crate::ids::MOMENTUM_RUMBLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Momentum Rumbler: Whenever this creature attacks, if it doesn't have first strike, put a first strike counter on it.
// Whenever this creature attacks, if it has first strike, it gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOMENTUM_RUMBLER, "Momentum Rumbler", "{3}{R}", &["Dinosaur"], 3, 3)
    .with_ability(Ability::triggered_if(
        Trigger::this_attacks(),
        Condition::Not(Box::new(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().with_keyword(Keyword::FirstStrike),
        })),
        vec![],
        put_counters(Objects::This, named("first strike"), 1),
    )
    .with_text("Whenever this creature attacks, if it doesn't have first strike, put a first strike counter on it."))
    .with_ability(Ability::triggered_if(
        Trigger::this_attacks(),
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().with_keyword(Keyword::FirstStrike),
        },
        vec![],
        Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
    )
    .with_text("Whenever this creature attacks, if it has first strike, it gains double strike until end of turn."))
}
