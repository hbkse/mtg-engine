use crate::helpers::*;
use crate::ids::TRAP_THE_TRESPASSERS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Trap the Trespassers: Secret council — Each player secretly votes for a creature you don't control, then those votes are revealed. For each creature with one or more votes, put that many stun counters on it, then tap it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAP_THE_TRESPASSERS, "Trap the Trespassers", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote_for_object(ObjectFilter::creature().opponent_controls()).secretly(),
            Effect::call("voted for", Objects::VotedFor),
            Effect::PutCounters {
                on: Objects::named("voted for"),
                counter: stun(),
                count: Amount::votes_for_objects(Objects::Affected),
            },
            Effect::Tap(Objects::named("voted for")),
        ]),
    )
}
