use crate::helpers::*;
use crate::ids::GIX_YAWGMOTH_PRAETOR;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost, That};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gix, Yawgmoth Praetor: Whenever a creature deals combat damage to one of your opponents, its controller may pay 1 life. If they do, they draw a card.
// {4}{B}{B}{B}, Discard X cards: Exile the top X cards of target opponent's library. You may play lands and cast spells from among cards exiled this way without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIX_YAWGMOTH_PRAETOR,
        "Gix, Yawgmoth Praetor",
        "{1}{B}{B}",
        &["Phyrexian", "Praetor"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOf(That::Triggering),
                cost: ResolutionCost::Life {
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::DrawCards {
                    player: PlayerRef::ControllerOf(That::Triggering),
                    count: Amount::Fixed(1),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature deals combat damage to one of your opponents, its controller may pay 1 life. If they do, they draw a card."),
    )
    // Rules 107.3a / 701.9a: X announced, then X cards discarded. Rule
    // 608.2g (Gix's rulings): the cards are played as the ability resolves,
    // lands only as a land play on your turn (305.2).
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{4}{B}{B}{B}")), Cost::DiscardX],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Target(0),
                        count: Box::new(Amount::X),
                    },
                    until_source_leaves: false,
                }.named("exiled"),
                Effect::cast_any_number(Objects::named("exiled"), true).playing_lands(),
            ]),
        )
        .with_text("{4}{B}{B}{B}, Discard X cards: Exile the top X cards of target opponent's library. You may play lands and cast spells from among cards exiled this way without paying their mana costs."),
    )
}
