use crate::helpers::*;
use crate::ids::DIAMOND_CITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Diamond City: This land enters with a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// {T}: Add {C}.
// {T}: Move a shield counter from this land onto target creature. Activate only if two or more creatures entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(DIAMOND_CITY, "Diamond City")
.with_ability(Ability::Static(StaticAbility::EntersWithCounters {
    filter: ObjectFilter::attached_self(),
    counter: CounterKind::shield(),
    count: Amount::Fixed(1),
    condition: None,
}))
.with_ability(Ability::tap_for_mana(ManaType::Colorless))
.with_ability(
    Ability::Activated(ActivatedAbility {
        // Rule 110.2: under your control as they entered.
        condition: Some(Condition::AmountAtLeast {
            amount: Amount::count_this_turn(EventFilter::enters(ObjectFilter::creature()).by(Who::You)),
            n: 2,
        }),
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::MoveCounters {
                from: Objects::This,
                to: Objects::Target(0),
                counter: Some(CounterKind::shield()),
                count: Some(Amount::Fixed(1)),
            },
        )
    })
    .with_text("{T}: Move a shield counter from this land onto target creature. Activate only if two or more creatures entered the battlefield under your control this turn."),
)
}
