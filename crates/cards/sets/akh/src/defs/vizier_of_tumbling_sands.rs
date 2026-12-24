use crate::ids::VIZIER_OF_TUMBLING_SANDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vizier of Tumbling Sands: {T}: Untap another target permanent.
// Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
// When you cycle this card, untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZIER_OF_TUMBLING_SANDS,
        "Vizier of Tumbling Sands",
        "{2}{U}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap another target permanent."),
    )
    .with_ability(Ability::cycling("{1}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("When you cycle this card, untap target permanent."),
    )
}
