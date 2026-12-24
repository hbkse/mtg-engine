use crate::ids::URUK_HAI_BERSERKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Uruk-hai Berserker: When this creature enters, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URUK_HAI_BERSERKER,
        "Uruk-hai Berserker",
        "{2}{B}",
        &["Orc", "Berserker"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::ring_tempts_you())
            .with_text("When this creature enters, the Ring tempts you."),
    )
}
