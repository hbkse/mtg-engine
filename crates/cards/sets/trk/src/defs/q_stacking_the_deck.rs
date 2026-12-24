use crate::ids::Q_STACKING_THE_DECK;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Q, Stacking the Deck: When Q enters, shuffle your library, then exile cards from the top of your library until you exile a nonland card. That nonland card gains "Exile a card from your hand: Create a copy of this card. You may cast the copy. Activate only during your turn and only if this card is exiled."
pub fn card() -> CardDefinition {
    let nonland_in_exile = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    // Rule 113.6b: the granted ability works from exile; the copy not cast
    // ceases to exist (707.12).
    let granted = Ability::Activated(ActivatedAbility {
        condition: Some(Condition::YourTurn),
        ..ActivatedAbility::new(
            vec![Cost::exile_cards(ObjectFilter::card_in_hand().you_own(), 1)],
            vec![],
            Effect::cast_copy_of(Objects::This, false),
        )
        .in_exile()
    })
    .with_text("Exile a card from your hand: Create a copy of this card. You may cast the copy. Activate only during your turn and only if this card is exiled.");
    CardDefinition::creature(
        Q_STACKING_THE_DECK,
        "Q, Stacking the Deck",
        "{2}{R}{R}",
        &["Q"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
            Effect::ExileFromTopUntil {
                player: PlayerRef::Controller,
                until: ExileUntil::Matching(nonland_in_exile()),
                with_source: false,
            }.named("exiled"),
            // "That nonland card" gains it for as long as it's exiled
            // (400.7: a new object once it leaves).
            Effect::Continuous {
                what: Objects::Matching(nonland_in_exile().among(Objects::named("exiled"))),
                kind: ContinuousEffectKind::GainAbility(Box::new(granted)),
                until_end_of_turn: false,
            },
        ]))
        .with_text("When Q enters, shuffle your library, then exile cards from the top of your library until you exile a nonland card. That nonland card gains \"Exile a card from your hand: Create a copy of this card. You may cast the copy. Activate only during your turn and only if this card is exiled.\""),
    )
}
