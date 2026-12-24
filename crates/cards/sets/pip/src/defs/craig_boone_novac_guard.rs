use crate::helpers::*;
use crate::ids::CRAIG_BOONE_NOVAC_GUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Craig Boone, Novac Guard: Reach, lifelink
// One for My Baby — Whenever you attack with two or more creatures, put two quest counters on Craig Boone. When you do, Craig Boone deals damage equal to the number of quest counters on it to up to one target creature unless that creature's controller has Craig Boone deal that much damage to them.
pub fn card() -> CardDefinition {
    // Rule 608.2h: as it last existed, once it has left.
    let quest_counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("quest")),
    };
    CardDefinition::creature(CRAIG_BOONE_NOVAC_GUARD, "Craig Boone, Novac Guard", "{1}{R}{W}", &["Human", "Soldier"], 3, 3).legendary().with_keywords(&[Keyword::Reach, Keyword::Lifelink]).with_ability(Ability::triggered(Trigger::attack(Who::You, 2), vec![], Effect::seq(vec![
 put_counters(Objects::This, named("quest"), 2).named("put"),
 // Rule 603.12a: once for every two counters put this way (if a
 // replacement effect changed how many).
 Effect::Repeat { times: Amount::DividedBy { of: Box::new(Amount::named("put")), divisor: 2, round_up: false }, effect: Box::new(Effect::ReflexiveTrigger {
   targets: vec![TargetSpec::creature().optional()],
   // "Up to one": with no target, there's no damage and nobody chooses.
   effect: Box::new(Effect::when(Condition::Matches { what: Objects::Target(0), filter: ObjectFilter::creature() }, Effect::ChosenBy { chooser: PlayerRef::ControllerOfTarget(0), effect: Box::new(Effect::ChoiceOf(vec![
     Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)), amount: quest_counters() },
     Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: quest_counters() },
   ])) })),
 }) },
 ])).with_text("One for My Baby — Whenever you attack with two or more creatures, put two quest counters on Craig Boone. When you do, Craig Boone deals damage equal to the number of quest counters on it to up to one target creature unless that creature's controller has Craig Boone deal that much damage to them."))
}
