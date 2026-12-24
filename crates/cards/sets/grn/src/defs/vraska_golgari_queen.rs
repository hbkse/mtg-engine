use crate::helpers::*;
use crate::ids::VRASKA_GOLGARI_QUEEN;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vraska, Golgari Queen: +2: You may sacrifice another permanent. If you do, you gain 1 life and draw a card.
// −3: Destroy target nonland permanent with mana value 3 or less.
// −9: You get an emblem with "Whenever a creature you control deals combat damage to a player, that player loses the game."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VRASKA_GOLGARI_QUEEN,
        "Vraska, Golgari Queen",
        "{2}{B}{G}",
        "Vraska",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().you_control().other(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::gain_life(1),
                    Effect::draw(1),
                ]))),
                otherwise: None,
            },
        )
        .with_text("+2: You may sacrifice another permanent. If you do, you gain 1 life and draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(nonland_permanent().max_mana_value(3))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target nonland permanent with mana value 3 or less."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::deals_damage(
                        creatures_you_control(),
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ),
                    vec![],
                    Effect::LoseGame {
                        player: PlayerRef::Triggering,
                    },
                )
                .with_text("Whenever a creature you control deals combat damage to a player, that player loses the game.")],
            },
        )
        .with_text("−9: You get an emblem with \"Whenever a creature you control deals combat damage to a player, that player loses the game.\""),
    )
}
