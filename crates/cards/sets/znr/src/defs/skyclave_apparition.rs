use crate::helpers::*;
use crate::ids::SKYCLAVE_APPARITION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Skyclave Apparition: When this creature enters, exile up to one target nonland, nontoken permanent you don't control with mana value 4 or less.
// When this creature leaves the battlefield, the exiled card's owner creates an X/X blue Illusion creature token, where X is the mana value of the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYCLAVE_APPARITION,
        "Skyclave Apparition",
        "{1}{W}{W}",
        &["Kor", "Spirit"],
        2,
        2,
    )
    .with_ability(
        // Rule 607.2a: exiled "with" it, for the leaves trigger.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .not_type(CardType::Land)
                    .token(false)
                    .opponent_controls()
                    .max_mana_value(4),
            )
            .optional()],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile up to one target nonland, nontoken permanent you don't control with mana value 4 or less."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .exiled_with_source()
                                    .owned_by(ControllerFilter::ThatPlayer),
                            ),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                    Effect::sized_tokens_for(
                        PlayerRef::ThatPlayer,
                        token("znr", token_ids::ILLUSION_X_X_BLUE),
                        Amount::Fixed(1),
                        Amount::Quantity {
                            of: Objects::ExiledWithThis,
                            what: Quantity::ManaValue,
                        },
                    ),
                )),
            },
        )
        .with_text("When this creature leaves the battlefield, the exiled card's owner creates an X/X blue Illusion creature token, where X is the mana value of the exiled card."),
    )
}
