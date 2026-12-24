use crate::helpers::*;
use crate::ids::DIRGE_BAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dirge Bat: Mutate {4}{B}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Flash
// Flying
// Whenever this creature mutates, destroy target creature or planeswalker an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIRGE_BAT, "Dirge Bat", "{2}{B}{B}", &["Bat"], 3, 3)
        .mutate("{4}{B}{B}")
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_mutates(),
                vec![TargetSpec::object(
                    creature_or_planeswalker().opponent_controls(),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Whenever this creature mutates, destroy target creature or planeswalker an opponent controls."),
        )
}
