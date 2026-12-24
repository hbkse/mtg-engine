use crate::ids::ABOMINATION_IRRADIATED_BRUTE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Abomination, Irradiated Brute: Trample
// Whenever a Gamma or Villain you control deals combat damage to a player, put that many +1/+1 counters on Abomination.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABOMINATION_IRRADIATED_BRUTE, "Abomination, Irradiated Brute", "{2}{G}{G}", &["Gamma", "Villain"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::permanent()
                        .subtype("Gamma")
                        .subtype("Villain")
                        .you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever a Gamma or Villain you control deals combat damage to a player, put that many +1/+1 counters on Abomination."),
        )
}
