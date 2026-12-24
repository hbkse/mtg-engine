use crate::helpers::*;
use crate::ids::SNAPDAX_APEX_OF_THE_HUNT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Snapdax, Apex of the Hunt: Mutate {2}{B/R}{W}{W} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Double strike
// Whenever this creature mutates, it deals 4 damage to target creature or planeswalker an opponent controls and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNAPDAX_APEX_OF_THE_HUNT,
        "Snapdax, Apex of the Hunt",
        "{1}{R}{W}{B}",
        &["Dinosaur", "Cat", "Nightmare"],
        3,
        5,
    )
    .legendary()
    .mutate("{2}{B/R}{W}{W}")
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![TargetSpec::object(
                creature_or_planeswalker().opponent_controls(),
            )],
            Effect::seq(vec![Effect::damage(4, 0), Effect::gain_life(4)]),
        )
        .with_text("Whenever this creature mutates, it deals 4 damage to target creature or planeswalker an opponent controls and you gain 4 life."),
    )
}
