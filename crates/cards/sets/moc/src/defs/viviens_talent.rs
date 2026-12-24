use crate::helpers::*;
use crate::ids::VIVIENS_TALENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vivien's Talent: Enchant planeswalker
// Enchanted planeswalker has "[+1]: Look at the top four cards of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."
// Whenever a nontoken creature you control enters, put a loyalty counter on enchanted planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VIVIENS_TALENT,
        "Vivien's Talent",
        "{1}{G}{G}",
        planeswalker(),
    )
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::loyalty(
            1,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("+1: Look at the top four cards of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().token(false)),
            vec![],
            put_counters(Objects::Attached, CounterKind::Loyalty, 1),
        )
        .with_text("Whenever a nontoken creature you control enters, put a loyalty counter on enchanted planeswalker."),
    )
}
