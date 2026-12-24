use crate::ids::BATTLE_MAMMOTH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Battle Mammoth: Trample
// Whenever a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card.
// Foretell {2}{G}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLE_MAMMOTH,
        "Battle Mammoth",
        "{3}{G}{G}",
        &["Elephant"],
        6,
        5,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::permanent().you_control(), Who::Opponent),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card."),
    )
    .with_ability(Ability::foretell("{2}{G}{G}"))
}
