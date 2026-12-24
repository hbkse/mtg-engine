use crate::helpers::*;
use crate::ids::VRASKA_THE_CUTTING_GLARE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vraska, the Cutting Glare: Deathtouch When Vraska enters, if you control six or more lands, destroy target permanent an opponent controls. They create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VRASKA_THE_CUTTING_GLARE,
        "Vraska, the Cutting Glare",
        "{B}{B}{G}",
        &["Gorgon", "Assassin"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AmountAtLeast {
                amount: count(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
                n: 6,
            },
            vec![TargetSpec::permanent().opponent_controls()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::CreateTokens {
                    player: PlayerRef::ControllerOfTarget(0),
                    token: Box::new(token("fra", token_ids::TREASURE)),
                    count: Amount::Fixed(1),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
        .with_text("When Vraska enters, if you control six or more lands, destroy target permanent an opponent controls. They create a Treasure token."),
    )
}
