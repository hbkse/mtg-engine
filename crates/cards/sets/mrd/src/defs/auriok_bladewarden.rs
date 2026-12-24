use crate::ids::AURIOK_BLADEWARDEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Auriok Bladewarden: {T}: Target creature gets +X/+X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    let its_power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        AURIOK_BLADEWARDEN,
        "Auriok Bladewarden",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: its_power(),
                toughness: its_power(),
            },
        )
        .with_text(
            "{T}: Target creature gets +X/+X until end of turn, where X is this creature's power.",
        ),
    )
}
