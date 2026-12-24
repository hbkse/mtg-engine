use crate::helpers::*;
use crate::ids::ALOE_ALCHEMIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Aloe Alchemist: Trample
// When this card becomes plotted, target creature gets +3/+2 and gains trample until end of turn.
// Plot {1}{G} (You may pay {1}{G} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALOE_ALCHEMIST,
        "Aloe Alchemist",
        "{1}{G}",
        &["Plant", "Warlock"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        // Rule 113.6k: it triggers in exile, where the card is.
        Ability::triggered(
            Trigger::becomes_plotted(),
            vec![TargetSpec::creature()],
            pump_and_grant(0, 3, 2, Keyword::Trample),
        )
        .with_text("When this card becomes plotted, target creature gets +3/+2 and gains trample until end of turn."),
    )
    .with_ability(Ability::plot("{1}{G}"))
}
