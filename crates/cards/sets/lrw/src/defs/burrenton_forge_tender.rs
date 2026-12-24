use crate::ids::BURRENTON_FORGE_TENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Burrenton Forge-Tender: Protection from red
// Sacrifice this creature: Prevent all damage a red source of your choice would deal this turn.
pub fn card() -> CardDefinition {
    let red = || ObjectFilter::in_zone(FilterZone::Any).color(Color::Red);
    CardDefinition::creature(
        BURRENTON_FORGE_TENDER,
        "Burrenton Forge-Tender",
        "{W}",
        &["Kithkin", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::ProtectionFrom(red()))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            // Rules 609.7a / 609.7b: the source is chosen as it resolves and
            // must still be red as it would deal the damage.
            DamageShield::dealt_by(Objects::named("source")).from_chosen_source(red()),
        )
        .with_text("Sacrifice this creature: Prevent all damage a red source of your choice would deal this turn."),
    )
}
