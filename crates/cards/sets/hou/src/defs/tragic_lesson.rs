use crate::helpers::*;
use crate::ids::TRAGIC_LESSON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tragic Lesson: Draw two cards. Then discard a card unless you return a land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRAGIC_LESSON, "Tragic Lesson", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::if_else(
                control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 1),
                Effect::ChoiceOf(vec![
                    Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                            1,
                        )
                        .named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])
                    .worded("Return a land you control to its owner's hand"),
                    discard(1).worded("Discard a card"),
                ]),
                discard(1),
            ),
        ]),
    )
}
