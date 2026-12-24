use crate::helpers::cost;
use crate::ids::ELITE_ARCANIST;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Elite Arcanist: When this creature enters, you may exile an instant card from your hand.
// {X}, {T}: Copy the exiled card. You may cast the copy without paying its mana cost. X is the mana value of the exiled card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_ARCANIST,
        "Elite Arcanist",
        "{3}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(CardType::Instant),
            min: 0,
            max: 1,
            destination: CardDestination::ExileWithSource,
            rest: RestDestination::Stay,
            together: vec![],
        })
        .with_text("When this creature enters, you may exile an instant card from your hand."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 107.3c: X is defined by the text, not chosen.
            x_is: Some(Amount::Quantity {
                of: Objects::ExiledWithThis,
                what: Quantity::ManaValue,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Mana(cost("{X}")), Cost::Tap],
                vec![],
                // Rules 707.12 / 112.1b: the copy is cast as this resolves
                // (declining the cast is declining the copy).
                Effect::cast_copy_of(Objects::ExiledWithThis, true),
            )
        })
        .with_text("{X}, {T}: Copy the exiled card. You may cast the copy without paying its mana cost. X is the mana value of the exiled card."),
    )
}
