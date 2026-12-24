use crate::helpers::*;
use crate::ids::TOPH_THE_BLIND_BANDIT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Toph, the Blind Bandit: When Toph enters, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// Toph's power is equal to the number of +1/+1 counters on lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPH_THE_BLIND_BANDIT,
        "Toph, the Blind Bandit",
        "{2}{G}",
        &["Human", "Warrior", "Ally"],
        0,
        3,
    )
    .legendary()
    .star_pt(true, false)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![land_you_control()],
            Effect::earthbend(0, 2),
        )
        .with_text("When Toph enters, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)"),
    )
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            what: Aggregate::TotalCounters(CounterKind::PlusOnePlusOne),
        },
        toughness: Amount::Fixed(3),
    }))
}
