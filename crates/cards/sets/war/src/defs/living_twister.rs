use crate::helpers::*;
use crate::ids::LIVING_TWISTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Living Twister: {1}{R}, Discard a land card: This creature deals 2 damage to any target.
// {G}: Return a tapped land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_TWISTER,
        "Living Twister",
        "{R}{R}{G}",
        &["Elemental"],
        2,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Land)),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{1}{R}, Discard a land card: This creature deals 2 damage to any target."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control()
                        .tapped(true),
                    1,
                )
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("{G}: Return a tapped land you control to its owner's hand."),
    )
}
