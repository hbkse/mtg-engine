use crate::helpers::*;
use crate::ids::ALLURING_SUITOR_DEADLY_DANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::*;

// Alluring Suitor: When you attack with exactly two creatures, transform this creature.
// // Deadly Dancer: Trample
// When this creature transforms into Deadly Dancer, add {R}{R}. Until end of turn, you don't lose this mana as steps and phases end.
// {R}{R}: This creature and another target creature each get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALLURING_SUITOR_DEADLY_DANCER, "Alluring Suitor", "{2}{R}", &["Vampire"], 2, 3)
    .with_ability(Ability::triggered(
        Trigger::On(EventFilter::attacked(Who::You).with(EventPredicate::AmountAtLeast(2)).with(EventPredicate::AmountAtMost(2))),
        vec![],
        Effect::Transform(Objects::This),
    )
    .with_text("When you attack with exactly two creatures, transform this creature."))
    .with_back_face(
        CardDefinition::creature(ALLURING_SUITOR_DEADLY_DANCER, "Deadly Dancer", "", &["Vampire"], 3, 3)
        .with_color_indicator(&[Color::Red])
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::triggered(
        Trigger::transforms_into_this(),
        vec![],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red]),
            restriction: None,
            rider: None,
            persistent: true,
        },
    )
    .with_text("When this creature transforms into Deadly Dancer, add {R}{R}. Until end of turn, you don't lose this mana as steps and phases end."))
        .with_ability(Ability::activated(
        vec![mana("{R}{R}")],
        vec![TargetSpec::object(ObjectFilter::creature().other())],
        Effect::seq(vec![Effect::pump_self(1, 0), Effect::pump(0, 1, 0)]),
    )
    .with_text("{R}{R}: This creature and another target creature each get +1/+0 until end of turn."))
    )
}
