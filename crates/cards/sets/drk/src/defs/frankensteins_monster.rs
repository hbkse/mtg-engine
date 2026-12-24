use crate::ids::FRANKENSTEINS_MONSTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Frankenstein's Monster: As this creature enters, exile X creature cards from your graveyard. If you can't, put this creature into its owner's graveyard instead of onto the battlefield. For each creature card exiled this way, this creature enters with a +2/+0, +1/+1, or +0/+2 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRANKENSTEINS_MONSTER,
        "Frankenstein's Monster",
        "{X}{B}{B}",
        &["Zombie"],
        0,
        1,
    )
    .with_ability(Ability::enters_only_if_you_exile_from_graveyard(
        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        Amount::X,
    ))
    .with_ability(Ability::enters_with_counters_of_choice(
        vec![
            CounterKind::power_toughness(2, 0),
            CounterKind::PlusOnePlusOne,
            CounterKind::power_toughness(0, 2),
        ],
        Amount::X,
    ))
}
