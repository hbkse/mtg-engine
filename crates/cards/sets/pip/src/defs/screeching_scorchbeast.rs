use crate::helpers::*;
use crate::ids::SCREECHING_SCORCHBEAST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::*;

// Screeching Scorchbeast: Flying, menace
// Whenever this creature attacks, each player gets two rad counters.
// Whenever one or more nonland cards are milled, you may create that many 2/2 black Zombie Mutant creature tokens. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCREECHING_SCORCHBEAST, "Screeching Scorchbeast", "{4}{B}{B}", &["Bat", "Mutant"], 5, 5)
.with_keywords(&[Keyword::Flying, Keyword::Menace])
.with_ability(
    Ability::when_attacks(Effect::rad_counters(PlayerRef::EachPlayer, 2)).with_text("Whenever this creature attacks, each player gets two rad counters."),
)
.with_ability(
    // Rule 603.2h: once it has created tokens this turn, it doesn't trigger
    // again.
    Ability::triggered(
        Trigger::OneOrMore(EventFilter::milled(
            Who::Any,
            ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
        )),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::DoneOnceThisTurn,
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("pip", token_ids::ZOMBIE_MUTANT),
                    Amount::EventAmount,
                ),
            ])),
        },
    )
    .do_only_once_each_turn()
    .with_text("Whenever one or more nonland cards are milled, you may create that many 2/2 black Zombie Mutant creature tokens. Do this only once each turn."),
)
}
