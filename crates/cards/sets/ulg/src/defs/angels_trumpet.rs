use crate::ids::ANGELS_TRUMPET;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Angel's Trumpet: All creatures have vigilance.
// At the beginning of each player's end step, tap all untapped creatures that player controls that didn't attack this turn. This artifact deals damage to the player equal to the number of creatures tapped this way.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ANGELS_TRUMPET, "Angel's Trumpet", "{3}")
.with_ability(Ability::grant(ObjectFilter::creature(), Keyword::Vigilance))
.with_ability(Ability::triggered(Trigger::step_begins(Step::End, Who::Any), vec![], Effect::seq(vec![Effect::Tap(Objects::Matching(ObjectFilter::creature().tapped(false).triggering_player_controls().with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))))).named("tapped"), Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Aggregate { over: Objects::named("tapped"), what: Aggregate::Count } }])).with_text("At the beginning of each player's end step, tap all untapped creatures that player controls that didn't attack this turn. This artifact deals damage to the player equal to the number of creatures tapped this way."))
}
