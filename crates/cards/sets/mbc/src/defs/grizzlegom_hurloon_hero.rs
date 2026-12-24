use crate::helpers::*;
use crate::ids::GRIZZLEGOM_HURLOON_HERO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Grizzlegom, Hurloon Hero: Rulebreaker — A deck with this commander can have any land cards.
// Whenever Grizzlegom attacks, create a 1/1 white Soldier creature token for each Plains you control. Draw a card for each Island you control. Each opponent loses 1 life for each Swamp you control. Put a +1/+1 counter on Grizzlegom for each Mountain you control. You gain 1 life for each Forest you control.
// No game here has a commander (rule 903.3), so Rulebreaker does nothing.
pub fn card() -> CardDefinition {
    // "Plains you control" are permanents of the land type (rule 205.3i).
    let lands = |t: &str| count(ObjectFilter::permanent().subtype(t).you_control());
    CardDefinition::creature(
        GRIZZLEGOM_HURLOON_HERO,
        "Grizzlegom, Hurloon Hero",
        "{5}{R}{G}",
        &["Minotaur", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 608.2c: in the order written, each count read as its turn comes.
            Effect::seq(vec![
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("ala", token_ids::SOLDIER_1_1_WHITE),
                    lands("Plains"),
                ),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: lands("Island"),
                },
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: lands("Swamp"),
                },
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: lands("Mountain"),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: lands("Forest"),
                },
            ]),
        )
        .with_text("Whenever Grizzlegom attacks, create a 1/1 white Soldier creature token for each Plains you control. Draw a card for each Island you control. Each opponent loses 1 life for each Swamp you control. Put a +1/+1 counter on Grizzlegom for each Mountain you control. You gain 1 life for each Forest you control."),
    )
}
