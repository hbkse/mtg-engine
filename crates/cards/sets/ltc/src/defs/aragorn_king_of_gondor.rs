use crate::helpers::*;
use crate::ids::ARAGORN_KING_OF_GONDOR;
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

// Aragorn, King of Gondor: Vigilance, lifelink
// When Aragorn enters, you become the monarch.
// Whenever Aragorn attacks, up to one target creature can't block this turn. If you're the monarch, creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARAGORN_KING_OF_GONDOR, "Aragorn, King of Gondor", "{1}{U}{R}{W}", &["Human", "Noble"], 4, 4).legendary()
.with_keywords(&[Keyword::Vigilance, Keyword::Lifelink])
.with_ability(Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When Aragorn enters, you become the monarch."))
.with_ability(Ability::triggered(Trigger::this_attacks(), vec![TargetSpec::creature().optional()], Effect::seq(vec![
    Effect::restrict(Objects::Target(0), Restriction::CantBlock),
    // Rule 611.2c: a rules change for the turn, covering creatures that
    // arrive later.
    Effect::when(Condition::you_are_the_monarch(), Effect::player_gets(PlayerRef::Controller, StaticAbility::Restriction { filter: ObjectFilter::creature(), restriction: Restriction::CantBlock })),
])).with_text("Whenever Aragorn attacks, up to one target creature can't block this turn. If you're the monarch, creatures can't block this turn."))
}
