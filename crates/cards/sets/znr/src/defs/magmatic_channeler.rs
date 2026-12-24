use crate::helpers::*;
use crate::ids::MAGMATIC_CHANNELER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Magmatic Channeler: As long as there are four or more instant and/or sorcery cards in your graveyard, this creature gets +3/+1.
// {T}, Discard a card: Exile the top two cards of your library, then choose one of them. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGMATIC_CHANNELER,
        "Magmatic Channeler",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(instant_or_sorcery_in_your_graveyard()),
            n: 4,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardCard],
            vec![],
            may_play_top(2, Some(1), PlayUntil::EndOfTurn),
        )
        .with_text("{T}, Discard a card: Exile the top two cards of your library, then choose one of them. You may play that card this turn."),
    )
}
