use crate::ids::ARCHIPELAGORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Archipelagore: Mutate {5}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, tap up to X target creatures, where X is the number of times this creature has mutated. Those creatures don't untap during their controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHIPELAGORE,
        "Archipelagore",
        "{5}{U}{U}",
        &["Leviathan"],
        7,
        7,
    )
    .mutate("{5}{U}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::creature().up_to(Amount::times_this_mutated())],
            Effect::seq(vec![
                Effect::Tap(Objects::EachTarget),
                Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
            ]),
        )
        .with_text("Whenever this creature mutates, tap up to X target creatures, where X is the number of times this creature has mutated. Those creatures don't untap during their controller's next untap step."),
    )
}
