use crate::ids::SKULLWINDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Skullwinder: Deathtouch
// When this creature enters, return target card from your graveyard to your hand, then choose an opponent. That player returns a card from their graveyard to their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKULLWINDER, "Skullwinder", "{2}{G}", &["Snake"], 1, 3)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    // The opponent is the only one to choose (rule 102.2),
                    // and chooses the card, untargeted (608.2d).
                    Effect::choose_objects(
                        PlayerRef::EachOpponent,
                        ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
                        1,
                    )
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("When this creature enters, return target card from your graveyard to your hand, then choose an opponent. That player returns a card from their graveyard to their hand."),
        )
}
