use crate::ids::BULWARK_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bulwark Giant: When this creature enters, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BULWARK_GIANT,
        "Bulwark Giant",
        "{5}{W}",
        &["Giant", "Soldier"],
        3,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(5))
            .with_text("When this creature enters, you gain 5 life."),
    )
}
