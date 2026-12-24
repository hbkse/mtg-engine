use crate::helpers::*;
use crate::ids::MICHELANGELO_ON_THE_SCENE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Michelangelo, On the Scene: Trample (This creature can deal excess combat damage to the player it's attacking.)
// Michelangelo enters with a +1/+1 counter on him for each land you control.
// When Michelangelo dies, return this card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MICHELANGELO_ON_THE_SCENE,
        "Michelangelo, On the Scene",
        "{4}{G}{G}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When Michelangelo dies, return this card to your hand."),
    )
}
