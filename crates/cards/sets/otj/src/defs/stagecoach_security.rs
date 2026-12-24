use crate::helpers::*;
use crate::ids::STAGECOACH_SECURITY;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Stagecoach Security: When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn.
// Plot {3}{W} (You may pay {3}{W} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAGECOACH_SECURITY,
        "Stagecoach Security",
        "{4}{W}",
        &["Human", "Soldier"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            pump_team(1, 1),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
        ]))
        .with_text("When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn."),
    )
    .with_ability(Ability::plot("{3}{W}"))
}
