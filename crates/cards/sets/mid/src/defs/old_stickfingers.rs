use crate::helpers::*;
use crate::ids::OLD_STICKFINGERS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Old Stickfingers: When you cast this spell, reveal cards from the top of your library until you reveal X creature cards. Put all creature cards revealed this way into your graveyard, then put the rest on the bottom of your library in a random order.
// Old Stickfingers's power and toughness are each equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    let x = Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::ValueOfX,
    };
    let creatures = || count(creature_card_in_your_graveyard());
    CardDefinition::creature(
        OLD_STICKFINGERS,
        "Old Stickfingers",
        "{X}{B}{G}",
        &["Horror"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(mtg_engine_core::card::CardType::Creature),
                destination: CardDestination::Graveyard,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: Some(x),
                choose: None,
            },
        )
        .with_text("When you cast this spell, reveal cards from the top of your library until you reveal X creature cards. Put all creature cards revealed this way into your graveyard, then put the rest on the bottom of your library in a random order."),
    )
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: creatures(),
            toughness: creatures(),
        },
    ))
}
