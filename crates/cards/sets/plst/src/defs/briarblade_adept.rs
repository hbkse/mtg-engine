use crate::helpers::*;
use crate::ids::BRIARBLADE_ADEPT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Briarblade Adept: Whenever this creature attacks, target creature an opponent controls gets -1/-1 until end of turn.
// Encore {3}{B} ({3}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIARBLADE_ADEPT,
        "Briarblade Adept",
        "{4}{B}",
        &["Elf", "Assassin"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::pump(0, -1, -1),
        )
        .with_text("Whenever this creature attacks, target creature an opponent controls gets -1/-1 until end of turn."),
    )
    .with_ability(Ability::encore("{3}{B}"))
}
