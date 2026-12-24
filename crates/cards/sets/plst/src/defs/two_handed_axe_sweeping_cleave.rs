use crate::ids::TWO_HANDED_AXE_SWEEPING_CLEAVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Two-Handed Axe: Whenever equipped creature attacks, double its power until end of turn.
// Equip {1}{R}
// // Sweeping Cleave: Target creature you control gains double strike until end of turn. (Then exile this card. You may cast the artifact later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        TWO_HANDED_AXE_SWEEPING_CLEAVE,
        "Two-Handed Axe",
        "{2}{R}",
        "{1}{R}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            // Rules 608.2h / 701.10b: its power as this resolves.
            Effect::double_power(Objects::Triggering),
        )
        .with_text("Whenever equipped creature attacks, double its power until end of turn."),
    )
    .with_adventure(
        CardDefinition::instant(TWO_HANDED_AXE_SWEEPING_CLEAVE, "Sweeping Cleave", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature().you_control()],
                Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
            ),
    )
}
