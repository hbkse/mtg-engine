use crate::ids::BLUE_MARVEL_ADAM_BRASHEAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blue Marvel, Adam Brashear: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// Whenever you draw your second card each turn, put a +1/+1 counter on Blue Marvel.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLUE_MARVEL_ADAM_BRASHEAR,
        "Blue Marvel, Adam Brashear",
        "{3}{U}{U}",
        &["Human", "Scientist", "Hero"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on Blue Marvel.",
        ),
    )
}
