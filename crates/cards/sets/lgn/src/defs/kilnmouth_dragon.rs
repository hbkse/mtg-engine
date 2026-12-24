use crate::helpers::*;
use crate::ids::KILNMOUTH_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Kilnmouth Dragon: Amplify 3 (As this creature enters, put three +1/+1 counters on it for each Dragon card you reveal in your hand.)
// Flying
// {T}: This creature deals damage equal to the number of +1/+1 counters on it to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KILNMOUTH_DRAGON, "Kilnmouth Dragon", "{5}{R}{R}", &["Dragon"], 5, 5)
        .with_ability(Ability::amplify(3))
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity { of: Objects::This, what: Quantity::Counters(CounterKind::PlusOnePlusOne) },
                },
            )
            .with_text("{T}: This creature deals damage equal to the number of +1/+1 counters on it to any target."),
        )
}
