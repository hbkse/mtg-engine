use crate::helpers::*;
use crate::ids::OCTAVIA_LIVING_THESIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Octavia, Living Thesis: This spell costs {8} less to cast if you have eight or more instant and/or sorcery cards in your graveyard.
// Ward {8}
// Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature has base power and toughness 8/8 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OCTAVIA_LIVING_THESIS,
        "Octavia, Living Thesis",
        "{8}{U}{U}",
        &["Elemental", "Octopus"],
        8,
        8,
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 8,
        per: None,
        condition: Some(Condition::AmountAtLeast {
            amount: count(instant_or_sorcery_in_your_graveyard()),
            n: 8,
        }),
    })
    .with_ability(Ability::ward("{8}", 0))
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![TargetSpec::creature()],
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Fixed(8),
                Amount::Fixed(8),
                true,
            ),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, target creature has base power and toughness 8/8 until end of turn."),
    )
}
