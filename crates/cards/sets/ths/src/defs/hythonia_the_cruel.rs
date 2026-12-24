use crate::ids::HYTHONIA_THE_CRUEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hythonia the Cruel: Deathtouch
// {6}{B}{B}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// When Hythonia becomes monstrous, destroy all non-Gorgon creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYTHONIA_THE_CRUEL,
        "Hythonia the Cruel",
        "{4}{B}{B}",
        &["Gorgon"],
        4,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::monstrosity(3, "{6}{B}{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().not_subtype("Gorgon"),
            )),
        )
        .with_text("When Hythonia becomes monstrous, destroy all non-Gorgon creatures."),
    )
}
