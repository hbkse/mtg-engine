use crate::helpers::*;
use crate::ids::TENURED_OILCASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tenured Oilcaster: Menace (This creature can't be blocked except by two or more creatures.)
// This creature gets +3/+0 as long as an opponent has eight or more cards in their graveyard.
// Whenever this creature attacks or blocks, each player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENURED_OILCASTER,
        "Tenured Oilcaster",
        "{3}{B}",
        &["Phyrexian", "Wizard"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(self_static(
        opponent_has_eight_in_graveyard(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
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
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature attacks or blocks, each player mills a card."),
    )
}
