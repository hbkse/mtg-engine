use crate::ids::KITSUNE_DIVINER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Kitsune Diviner: {T}: Tap target Spirit.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITSUNE_DIVINER,
        "Kitsune Diviner",
        "{W}",
        &["Fox", "Cleric"],
        0,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Spirit"),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target Spirit."),
    )
}
