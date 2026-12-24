use crate::helpers::*;
use crate::ids::ASSEMBLE_THE_LEGION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Assemble the Legion: At the beginning of your upkeep, put a muster counter on this enchantment. Then create a 1/1 red and white Soldier creature token with haste for each muster counter on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASSEMBLE_THE_LEGION, "Assemble the Legion", "{3}{R}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: named("muster"),
                        count: Amount::Fixed(1),
                    },
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("gtc", token_ids::SOLDIER_1_1_WHITE_RED)
                            .with_keywords(&[Keyword::Haste]),
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("muster")),
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, put a muster counter on this enchantment. Then create a 1/1 red and white Soldier creature token with haste for each muster counter on this enchantment."),
        )
}
