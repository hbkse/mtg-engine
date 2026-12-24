use crate::helpers::*;
use crate::ids::VAULT_12_THE_NECROPOLIS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vault 12: The Necropolis: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Each player gets three rad counters.
// II — Create X 2/2 black Zombie Mutant creature tokens, where X is the total number of rad counters among players.
// III — Put two +1/+1 counters on each creature you control that's a Zombie or Mutant.
pub fn card() -> CardDefinition {
    CardDefinition::saga(VAULT_12_THE_NECROPOLIS, "Vault 12: The Necropolis", "{4}{B}{B}")
.with_ability(
    Ability::chapter(&[1], vec![], Effect::rad_counters(PlayerRef::EachPlayer, 3)).with_text("I — Each player gets three rad counters."),
)
.with_ability(
    Ability::chapter(
        &[2],
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("pip", token_ids::ZOMBIE_MUTANT),
            // "The total number of rad counters among players": yours plus
            // your opponent's.
            Amount::Minus(
                Box::new(Amount::rad_counters(PlayerRef::Controller)),
                Box::new(Amount::Scaled(Box::new(Amount::rad_counters(PlayerRef::EachOpponent)), -1)),
            ),
        ),
    )
    .with_text("II — Create X 2/2 black Zombie Mutant creature tokens, where X is the total number of rad counters among players."),
)
.with_ability(
    Ability::chapter(
        &[3],
        vec![],
        Effect::PutCounters {
            on: Objects::Matching(creatures_you_control().any_of(vec![
                ObjectFilter::creature().subtype("Zombie"),
                ObjectFilter::creature().subtype("Mutant"),
            ])),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
        },
    )
    .with_text("III — Put two +1/+1 counters on each creature you control that's a Zombie or Mutant."),
)
}
