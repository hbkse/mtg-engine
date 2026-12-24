use crate::helpers::*;
use crate::ids::HIVESPINE_WOLVERINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hivespine Wolverine: When this creature enters, choose one —
// • Put a +1/+1 counter on target creature you control.
// • This creature fights target creature token.
// • Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIVESPINE_WOLVERINE,
        "Hivespine Wolverine",
        "{3}{G}{G}",
        &["Elemental", "Wolverine"],
        5,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(creatures_you_control())],
                    plus_one_counter_on(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::creature().token(true))],
                    Effect::Fight {
                        a: Objects::This,
                        b: Objects::Target(0),
                    },
                ),
                (
                    vec![TargetSpec::object(artifact_or_enchantment())],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on target creature you control.\n• This creature fights target creature token.\n• Destroy target artifact or enchantment."),
    )
}
