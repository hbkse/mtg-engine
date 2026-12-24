use crate::ids::LAVINIA_FOIL_TO_CONSPIRACY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Lavinia, Foil to Conspiracy: Vigilance
// Whenever you cast your second spell each turn, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {T}: Add {C}{C}. Activate only during an opponent's turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LAVINIA_FOIL_TO_CONSPIRACY, "Lavinia, Foil to Conspiracy", "{1}{W/U}{W/U}", &["Human", "Detective"], 2, 3)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
                vec![],
                Effect::investigate(),
            )
            .with_text("Whenever you cast your second spell each turn, investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")"),
        )
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(Condition::Not(Box::new(Condition::YourTurn))),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Colorless,
                    ManaType::Colorless,
                ])),
            )
        }))
}
