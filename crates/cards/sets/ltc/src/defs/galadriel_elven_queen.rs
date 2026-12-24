use crate::helpers::*;
use crate::ids::GALADRIEL_ELVEN_QUEEN;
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

// Galadriel, Elven-Queen: Will of the council — At the beginning of combat on your turn, if another Elf entered the battlefield under your control this turn, starting with you, each player votes for dominion or guidance. If dominion gets more votes, the Ring tempts you, then you put a +1/+1 counter on your Ring-bearer. If guidance gets more votes or the vote is tied, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GALADRIEL_ELVEN_QUEEN, "Galadriel, Elven-Queen", "{2}{G}{U}", &["Elf", "Noble"], 4, 5).legendary()
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::BeginningOfCombat, Who::You),
    Condition::happened_this_turn(EventFilter::enters(ObjectFilter::permanent().subtype("Elf").other()).by(Who::You)), vec![],
    Effect::seq(vec![
        Effect::vote(&["dominion", "guidance"]),
        Effect::if_else(Condition::more_votes(0, 1),
            Effect::seq(vec![Effect::ring_tempts_you(), plus_counter(Objects::Matching(ObjectFilter::creature().you_control().ring_bearer(true)))]),
            Effect::draw(1)),
    ])).with_text("Will of the council — At the beginning of combat on your turn, if another Elf entered the battlefield under your control this turn, starting with you, each player votes for dominion or guidance. If dominion gets more votes, the Ring tempts you, then you put a +1/+1 counter on your Ring-bearer. If guidance gets more votes or the vote is tied, draw a card."))
}
