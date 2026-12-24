use crate::helpers::*;
use crate::ids::RAGE_FORGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Rage Forger: When this creature enters, put a +1/+1 counter on each other Shaman creature you control.
// Whenever a creature you control with a +1/+1 counter on it attacks, you may have that creature deal 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGE_FORGER, "Rage Forger", "{2}{R}", &["Elemental", "Shaman"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(creatures_you_control().subtype("Shaman").other()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this creature enters, put a +1/+1 counter on each other Shaman creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::Optional {
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::Triggering,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(1),
                    }),
                },
            )
            .with_text("Whenever a creature you control with a +1/+1 counter on it attacks, you may have that creature deal 1 damage to target player or planeswalker."),
        )
}
