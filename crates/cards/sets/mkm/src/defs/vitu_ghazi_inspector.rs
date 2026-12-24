use crate::helpers::*;
use crate::ids::VITU_GHAZI_INSPECTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vitu-Ghazi Inspector: As an additional cost to cast this spell, you may collect evidence 6. (Exile cards with total mana value 6 or greater from your graveyard.)
// Reach
// When this creature enters, if evidence was collected, put a +1/+1 counter on target creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VITU_GHAZI_INSPECTOR,
        "Vitu-Ghazi Inspector",
        "{1}{G}",
        &["Elf", "Detective"],
        1,
        3,
    )
    .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(6)))
    .with_keywords(&[Reach])
    .with_ability(
        // Rules 701.59c / 400.7d.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AdditionalCostPaid,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::gain_life(2),
            ]),
        )
        .with_text("When this creature enters, if evidence was collected, put a +1/+1 counter on target creature and you gain 2 life."),
    )
}
