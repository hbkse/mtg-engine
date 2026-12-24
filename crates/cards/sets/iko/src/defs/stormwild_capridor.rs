use crate::ids::STORMWILD_CAPRIDOR;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Stormwild Capridor: Flying
// If noncombat damage would be dealt to this creature, prevent that damage. Put a +1/+1 counter on this creature for each 1 damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMWILD_CAPRIDOR,
        "Stormwild Capridor",
        "{2}{W}",
        &["Bird", "Goat"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rules 615.5 / 615.12: unpreventable damage gives no counters.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(false),
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::PreventedThisWay,
        })),
    }))
}
