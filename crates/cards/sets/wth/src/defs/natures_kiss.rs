use crate::helpers::*;
use crate::ids::NATURES_KISS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nature's Kiss: Enchant creature
// {1}, Exile the top card of your graveyard: Enchanted creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NATURES_KISS,
        "Nature's Kiss",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::ExileMatching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .top_of_graveyard_among(ObjectFilter::card_in_graveyard()),
                ),
            ],
            vec![],
            Effect::pump(Objects::Attached, 1, 1),
        )
        .with_text("{1}, Exile the top card of your graveyard: Enchanted creature gets +1/+1 until end of turn."),
    )
}
