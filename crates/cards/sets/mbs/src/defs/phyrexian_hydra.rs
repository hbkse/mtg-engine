use crate::ids::PHYREXIAN_HYDRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Phyrexian Hydra: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// If damage would be dealt to this creature, prevent that damage. Put a -1/-1 counter on this creature for each 1 damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_HYDRA,
        "Phyrexian Hydra",
        "{3}{G}{G}",
        &["Phyrexian", "Hydra"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Infect])
    // Rules 615.5 / 615.12: one counter for each 1 damage prevented,
    // none for unpreventable damage.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::PreventedThisWay,
        })),
    }))
}
