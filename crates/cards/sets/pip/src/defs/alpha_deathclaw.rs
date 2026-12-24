use crate::ids::ALPHA_DEATHCLAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Alpha Deathclaw: Menace, trample
// When this creature enters or becomes monstrous, destroy target permanent.
// {5}{B}{G}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALPHA_DEATHCLAW,
        "Alpha Deathclaw",
        "{4}{B}{G}",
        &["Lizard", "Mutant"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Menace, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::becomes_monstrous(ObjectFilter::attached_self()),
            ]),
            vec![TargetSpec::permanent()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters or becomes monstrous, destroy target permanent."),
    )
    .with_ability(Ability::monstrosity(4, "{5}{B}{G}"))
}
