use crate::helpers::*;
use crate::ids::CUNNING_BANDIT_AZAMUKI_TREACHERY_INCARNATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Cunning Bandit: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
// At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it.
// // Azamuki, Treachery Incarnate: Remove a ki counter from Azamuki: Gain control of target creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CUNNING_BANDIT_AZAMUKI_TREACHERY_INCARNATE, "Cunning Bandit", "{1}{R}{R}", &["Human", "Warrior"], 2, 2)
.with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().subtype("Spirit"),
                    ObjectFilter::spell().subtype("Arcane"),
                ]),
            ),
            vec![],
            Effect::Optional { effect: Box::new(put_counters(Objects::This, named("ki"), 1)) },
        )
        .with_text("Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature."),
    )
.with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("ki")) },
                n: 2,
            },
            vec![],
            Effect::Optional { effect: Box::new(Effect::Flip(Objects::This)) },
        )
        .with_text("At the beginning of the end step, if there are two or more ki counters on this creature, you may flip it."),
    )
.flips_into(CardDefinition::creature(CUNNING_BANDIT_AZAMUKI_TREACHERY_INCARNATE, "Azamuki, Treachery Incarnate", "", &["Spirit"], 5, 2)
.legendary()
.with_ability(Ability::activated(vec![Cost::RemoveCounters { counter: named("ki"), count: 1 }], vec![TargetSpec::creature()], Effect::GainControl { what: Objects::Target(0), player: PlayerRef::Controller, until_end_of_turn: true }).with_text("Remove a ki counter from Azamuki: Gain control of target creature until end of turn.")))
}
