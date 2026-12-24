use crate::ids::BEBOP_ROCKSTEADY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Bebop & Rocksteady: Whenever Bebop & Rocksteady attack or block, sacrifice a permanent unless you discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEBOP_ROCKSTEADY,
        "Bebop & Rocksteady",
        "{1}{B/G}{B/G}",
        &["Boar", "Rhino", "Mutant"],
        7,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: None,
                otherwise: Some(Box::new(Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().you_control(),
                    count: Amount::Fixed(1),
                })),
            },
        )
        .with_text("Whenever Bebop & Rocksteady attack or block, sacrifice a permanent unless you discard a card."),
    )
}
