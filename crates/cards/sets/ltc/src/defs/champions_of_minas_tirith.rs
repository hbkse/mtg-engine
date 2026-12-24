use crate::helpers::*;
use crate::ids::CHAMPIONS_OF_MINAS_TIRITH;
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

// Champions of Minas Tirith: When this creature enters, you become the monarch.
// At the beginning of combat on each opponent's turn, if you're the monarch, that opponent may pay {X}, where X is the number of cards in their hand. If they don't, they can't attack you this combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAMPIONS_OF_MINAS_TIRITH, "Champions of Minas Tirith", "{5}{W}", &["Human", "Soldier"], 4, 6)
.with_ability(Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When this creature enters, you become the monarch."))
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::BeginningOfCombat, Who::Opponent), Condition::you_are_the_monarch(), vec![],
    Effect::PayOrElse {
        payer: PlayerRef::Triggering,
        cost: ResolutionCost::ManaAmount { amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer)) },
        then: None,
        otherwise: Some(Box::new(Effect::UntilEndOfCombat(Box::new(Effect::player_gets(PlayerRef::Controller, StaticAbility::Restriction {
            filter: ObjectFilter::creature().opponent_controls(),
            restriction: Restriction::cant_attack_player(Who::You),
        }))))),
    }).with_text("At the beginning of combat on each opponent's turn, if you're the monarch, that opponent may pay {X}, where X is the number of cards in their hand. If they don't, they can't attack you this combat."))
}
