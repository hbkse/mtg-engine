use crate::helpers::*;
use crate::ids::SOUL_OF_INNISTRAD;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Soul of Innistrad: Deathtouch
// {3}{B}{B}: Return up to three target creature cards from your graveyard to your hand.
// {3}{B}{B}, Exile this card from your graveyard: Return up to three target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let up_to_three =
        || vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(3))];
    CardDefinition::creature(
        SOUL_OF_INNISTRAD,
        "Soul of Innistrad",
        "{4}{B}{B}",
        &["Avatar"],
        6,
        6,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}{B}")],
            up_to_three(),
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("{3}{B}{B}: Return up to three target creature cards from your graveyard to your hand."),
    )
    .with_ability(
        // Rule 113.6: this ability works from the graveyard.
        from_graveyard(
            vec![mana("{3}{B}{B}"), Cost::ExileThis],
            up_to_three(),
            Effect::ReturnToHand(Objects::EachTarget),
            false,
        )
        .with_text("{3}{B}{B}, Exile this card from your graveyard: Return up to three target creature cards from your graveyard to your hand."),
    )
}
