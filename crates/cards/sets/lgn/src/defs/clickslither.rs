use crate::helpers::*;
use crate::ids::CLICKSLITHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Clickslither: Haste
// Sacrifice a Goblin: This creature gets +2/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLICKSLITHER,
        "Clickslither",
        "{1}{R}{R}{R}",
        &["Insect"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![sacrifice_a("Goblin")],
            vec![],
            pump_and_grant(Objects::This, 2, 2, Keyword::Trample),
        )
        .with_text(
            "Sacrifice a Goblin: This creature gets +2/+2 and gains trample until end of turn.",
        ),
    )
}
