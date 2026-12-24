use crate::helpers::*;
use crate::ids::SOUL_SHEPHERD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Soul Shepherd: {W}, Exile a creature card from your graveyard: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_SHEPHERD,
        "Soul Shepherd",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{W}"),
                Cost::ExileMatching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Creature),
                ),
            ],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{W}, Exile a creature card from your graveyard: You gain 1 life."),
    )
}
