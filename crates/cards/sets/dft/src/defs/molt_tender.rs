use crate::helpers::*;
use crate::ids::MOLT_TENDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Molt Tender: {T}: Mill a card. (Put the top card of your library into your graveyard.)
// {T}, Exile a card from your graveyard: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOLT_TENDER,
        "Molt Tender",
        "{G}",
        &["Insect", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{T}: Mill a card."),
    )
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own()),
        ],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
