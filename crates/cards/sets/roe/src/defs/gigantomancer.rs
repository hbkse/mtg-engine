use crate::helpers::*;
use crate::ids::GIGANTOMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gigantomancer: {1}: Target creature you control has base power and toughness 7/7 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIGANTOMANCER,
        "Gigantomancer",
        "{7}{G}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::creature().you_control()],
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Fixed(7),
                Amount::Fixed(7),
                true,
            ),
        )
        .with_text(
            "{1}: Target creature you control has base power and toughness 7/7 until end of turn.",
        ),
    )
}
