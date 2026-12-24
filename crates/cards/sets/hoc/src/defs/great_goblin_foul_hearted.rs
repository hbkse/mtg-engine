use crate::ids::GREAT_GOBLIN_FOUL_HEARTED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Great Goblin, Foul-Hearted: Whenever Great Goblin enters or attacks, amass Goblins 3. (Put three +1/+1 counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
// Armies you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREAT_GOBLIN_FOUL_HEARTED,
        "Great Goblin, Foul-Hearted",
        "{3}{B}{R}",
        &["Goblin", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::amass_you("Goblin", 3),
        )
        .with_text("Whenever Great Goblin enters or attacks, amass Goblins 3."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Army").you_control(),
        Keyword::Trample,
    ))
}
