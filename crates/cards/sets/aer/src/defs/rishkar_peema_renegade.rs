use crate::helpers::*;
use crate::ids::RISHKAR_PEEMA_RENEGADE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Rishkar, Peema Renegade: When Rishkar enters, put a +1/+1 counter on each of up to two target creatures.
// Each creature you control with a counter on it has "{T}: Add {G}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RISHKAR_PEEMA_RENEGADE,
        "Rishkar, Peema Renegade",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text(
            "When Rishkar enters, put a +1/+1 counter on each of up to two target creatures.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with_any_counter(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        )),
    }))
}
