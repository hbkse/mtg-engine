use crate::helpers::*;
use crate::ids::UURG_SPAWN_OF_TURG;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Uurg, Spawn of Turg: Uurg's power is equal to the number of land cards in your graveyard.
// At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// {B}{G}, Sacrifice a land: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UURG_SPAWN_OF_TURG,
        "Uurg, Spawn of Turg",
        "{B}{B}{G}",
        &["Frog", "Beast"],
        0,
        5,
    )
    .legendary()
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Land),
            ),
            toughness: Amount::Fixed(5),
        },
    ))
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(1))
            .with_text("At the beginning of your upkeep, surveil 1."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}{G}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::gain_life(2),
        )
        .with_text("{B}{G}, Sacrifice a land: You gain 2 life."),
    )
}
