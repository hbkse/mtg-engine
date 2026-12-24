use crate::ids::BLOATFLY_SWARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bloatfly Swarm: Flying
// This creature enters with five +1/+1 counters on it.
// If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that damage, remove that many +1/+1 counters from it, then give each player a rad counter for each +1/+1 counter removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOATFLY_SWARM,
        "Bloatfly Swarm",
        "{3}{B}",
        &["Insect", "Mutant"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(5),
        condition: None,
    }))
    // Rules 615.1a / 615.5: "that many" is the damage prevented.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne)),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::seq(vec![
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            }
            .named("removed"),
            Effect::rad_counters(PlayerRef::EachPlayer, Amount::named("removed")),
        ]))),
    }))
}
