use crate::ids::GREENHOUSE_PROPAGATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Greenhouse Propagator: Whenever another creature you control enters, you gain 1 life.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREENHOUSE_PROPAGATOR,
        "Greenhouse Propagator",
        "{2}{G}",
        &["Cat", "Druid"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().other()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature you control enters, you gain 1 life."),
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
