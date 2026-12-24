use crate::helpers::*;
use crate::ids::BATROC_THE_LEAPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Batroc the Leaper: Multikicker {2} (You may pay an additional {2} any number of times as you cast this spell.)
// Batroc enters with a +1/+1 counter on him for each time he was kicked.
// When Batroc enters, he deals damage equal to his power to each of up to X targets, where X is the number of times he was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATROC_THE_LEAPER, "Batroc the Leaper", "{1}{R}", &["Human", "Villain"], 2, 2)
    .legendary()
    .with_ability(Ability::multikicker("{2}"))
    .with_ability(enters_with_plus_one_counter_per_kick())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target().up_to(times_kicked())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When Batroc enters, he deals damage equal to his power to each of up to X targets, where X is the number of times he was kicked."),
    )
}
