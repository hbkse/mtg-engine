use crate::ids::SARUMAN_THE_WHITE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Saruman the White: Ward {2}
// Whenever you cast your second spell each turn, amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARUMAN_THE_WHITE,
        "Saruman the White",
        "{4}{U}",
        &["Avatar", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::amass_you("Orc", 2),
        )
        .with_text("Whenever you cast your second spell each turn, amass Orcs 2."),
    )
}
