use crate::helpers::*;
use crate::ids::MINDBLAZE;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Mindblaze: Choose a nonland card name and a number greater than 0. Target player reveals their library. If that library contains exactly the chosen number of cards with the chosen name, Mindblaze deals 8 damage to that player. Then that player shuffles.
pub fn card() -> CardDefinition {
    let library = || ObjectFilter::card_in_library().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::sorcery(MINDBLAZE, "Mindblaze", "{5}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
            Effect::ChooseNumber { min: 1, max: None },
            Effect::Reveal(Objects::Matching(library())),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::Minus(
                        Box::new(count(library().chosen_name())),
                        Box::new(Amount::ChosenNumber),
                    ),
                    n: 0,
                },
                Effect::damage(8, 0),
            ),
            Effect::Shuffle {
                player: PlayerRef::Target(0),
            },
        ]),
    )
}
