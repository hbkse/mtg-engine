use crate::ids::BURROG_BEFUDDLER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Burrog Befuddler: Flash. When this creature enters, target creature an opponent controls gets -1/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURROG_BEFUDDLER,
        "Burrog Befuddler",
        "{1}{U}",
        &["Frog", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature().opponent_controls()],
        Effect::pump(0, -1, 0),
    ).with_text("When this creature enters, target creature an opponent controls gets -1/-0 until end of turn."))
}
