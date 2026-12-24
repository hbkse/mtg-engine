use crate::helpers::*;
use crate::ids::CAVALIER_OF_DAWN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cavalier of Dawn: Vigilance
// When this creature enters, destroy up to one target nonland permanent. Its controller creates a 3/3 colorless Golem artifact creature token.
// When this creature dies, return target artifact or enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVALIER_OF_DAWN,
        "Cavalier of Dawn",
        "{2}{W}{W}{W}",
        &["Elemental", "Knight"],
        4,
        6,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent()).up_to(Amount::Fixed(1))],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Its controller, by last known information once it's
                // destroyed, creates the token whether or not it was.
                Effect::CreateTokens {
                    player: PlayerRef::ControllerOfTarget(0),
                    token: Box::new(token("m20", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT)),
                    count: Amount::Fixed(1),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
        .with_text("When this creature enters, destroy up to one target nonland permanent. Its controller creates a 3/3 colorless Golem artifact creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Artifact, CardType::Enchantment])
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature dies, return target artifact or enchantment card from your graveyard to your hand."),
    )
}
