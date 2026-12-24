use crate::helpers::*;
use crate::ids::LIARS_PENDULUM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Liar's Pendulum: {2}, {T}: Choose a card name. Target opponent guesses whether a card with that name is in your hand. You may reveal your hand. If you do and your opponent guessed wrong, draw a card.
pub fn card() -> CardDefinition {
    let may_reveal = |then: Vec<Effect>| Effect::Optional {
        effect: Box::new(Effect::seq(
            [
                vec![Effect::Reveal(Objects::Matching(
                    ObjectFilter::card_in_hand().you_control(),
                ))],
                then,
            ]
            .concat(),
        )),
    };
    CardDefinition::artifact(LIARS_PENDULUM, "Liar's Pendulum", "{1}")
.with_ability(Ability::activated(
    vec![mana("{2}"), Cost::Tap],
    vec![TargetSpec::opponent()],
    Effect::seq(vec![
        Effect::ChooseCardName(EnterChoiceKind::CardName),
        Effect::guesses(
            PlayerRef::Target(0),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().you_control().chosen_name()),
                n: 1,
            },
            may_reveal(vec![Effect::draw(1)]),
            may_reveal(vec![]),
        ),
    ]),
).with_text("{2}, {T}: Choose a card name. Target opponent guesses whether a card with that name is in your hand. You may reveal your hand. If you do and your opponent guessed wrong, draw a card."))
}
