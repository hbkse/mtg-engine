use crate::ids::LONGHORN_SHARPSHOOTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Longhorn Sharpshooter: Reach
// When this card becomes plotted, it deals 2 damage to any target.
// Plot {3}{R} (You may pay {3}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONGHORN_SHARPSHOOTER,
        "Longhorn Sharpshooter",
        "{2}{R}",
        &["Minotaur", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        // Rule 113.6k: it triggers in exile, where the card is.
        Ability::triggered(
            Trigger::becomes_plotted(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this card becomes plotted, it deals 2 damage to any target."),
    )
    .with_ability(Ability::plot("{3}{R}"))
}
