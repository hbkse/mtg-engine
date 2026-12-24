use crate::ids::RATTLEBACK_APOTHECARY;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, Lifelink, Menace},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rattleback Apothecary: Deathtouch
// Whenever you commit a crime, target creature you control gains your choice of menace or lifelink until end of turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RATTLEBACK_APOTHECARY,
        "Rattleback Apothecary",
        "{2}{B}",
        &["Gorgon", "Warlock"],
        3,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::commits_crime(Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::Target(0), Menace),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
            ]),
        )
        .with_text("Whenever you commit a crime, target creature you control gains your choice of menace or lifelink until end of turn."),
    )
}
