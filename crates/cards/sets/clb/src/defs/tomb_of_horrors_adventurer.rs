use crate::ids::TOMB_OF_HORRORS_ADVENTURER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tomb of Horrors Adventurer: When this creature enters, you take the initiative.
// Whenever you cast your second spell each turn, copy it. If you've completed a dungeon, copy that spell twice instead. You may choose new targets for the copies. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOMB_OF_HORRORS_ADVENTURER, "Tomb of Horrors Adventurer", "{5}{U}", &["Elf", "Monk"], 4, 4)
        .with_ability(Ability::when_enters(Effect::take_the_initiative()).with_text("When this creature enters, you take the initiative."))
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![],
                Effect::copy_spell(Objects::Triggering).times(Amount::IfElse {
                    condition: Box::new(Condition::completed_dungeon(None)),
                    then: Box::new(Amount::Fixed(2)),
                    otherwise: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("Whenever you cast your second spell each turn, copy it. If you've completed a dungeon, copy that spell twice instead. You may choose new targets for the copies. (A copy of a permanent spell becomes a token.)"),
        )
}
