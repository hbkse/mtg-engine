use crate::helpers::*;
use crate::ids::X_23_DEADLY_WEAPON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// X-23, Deadly Weapon: Whenever another Mutant you control enters, put a +1/+1 counter on that creature and a +1/+1 counter on X-23.
pub fn card() -> CardDefinition {
    CardDefinition::creature(X_23_DEADLY_WEAPON, "X-23, Deadly Weapon", "{2}{G}", &["Mutant", "Berserker", "Hero"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .subtype("Mutant")
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::Triggering),
                    plus_one_counter_on(Objects::This),
                ]),
            )
            .with_text("Whenever another Mutant you control enters, put a +1/+1 counter on that creature and a +1/+1 counter on X-23."),
        )
}
