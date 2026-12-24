use crate::ids::GLADEHART_CAVALRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gladehart Cavalry: When this creature enters, support 6. (Put a +1/+1 counter on each of up to six other target creatures.)
// Whenever a creature you control with a +1/+1 counter on it dies, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLADEHART_CAVALRY,
        "Gladehart Cavalry",
        "{5}{G}{G}",
        &["Elf", "Knight"],
        6,
        6,
    )
    // Rule 701.41a.
    .with_ability(Ability::support_on_enter(6))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature()
                    .you_control()
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
            vec![],
            Effect::gain_life(2),
        )
        .with_text(
            "Whenever a creature you control with a +1/+1 counter on it dies, you gain 2 life.",
        ),
    )
}
