use crate::helpers::*;
use crate::ids::CHEVILL_BANE_OF_MONSTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chevill, Bane of Monsters: Deathtouch
// At the beginning of your upkeep, if your opponents control no permanents with bounty counters on them, put a bounty counter on target creature or planeswalker an opponent controls.
// Whenever a permanent an opponent controls with a bounty counter on it dies, you gain 3 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHEVILL_BANE_OF_MONSTERS, "Chevill, Bane of Monsters", "{B}{G}", &["Human", "Rogue"], 1, 3)
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::triggered_if(
        Trigger::your_upkeep(),
        Condition::Not(Box::new(one_exists(ObjectFilter::permanent().opponent_controls().with_counter(named("bounty"))))),
        vec![TargetSpec::object(creature_or_planeswalker().opponent_controls())],
        put_counters(Objects::Target(0), named("bounty"), 1),
    )
    .with_text("At the beginning of your upkeep, if your opponents control no permanents with bounty counters on them, put a bounty counter on target creature or planeswalker an opponent controls."))
    .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::permanent().opponent_controls().with_counter(named("bounty"))),
        vec![],
        Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
    )
    .with_text("Whenever a permanent an opponent controls with a bounty counter on it dies, you gain 3 life and draw a card."))
}
