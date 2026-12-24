use crate::helpers::*;
use crate::ids::CARTEL_ARISTOCRAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Cartel Aristocrat: Sacrifice another creature: This creature gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARTEL_ARISTOCRAT,
        "Cartel Aristocrat",
        "{W}{B}",
        &["Human", "Advisor"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            // "The color of your choice": one of the five, chosen on resolution.
            Effect::ChoiceOf(
                [Color::White, Color::Blue, Color::Black, Color::Red, Color::Green]
                    .into_iter()
                    .map(|color| {
                        Effect::gain_ability(
                            Objects::This,
                            Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(color)),
                        )
                    })
                    .collect(),
            ),
        )
        .with_text("Sacrifice another creature: This creature gains protection from the color of your choice until end of turn."),
    )
}
