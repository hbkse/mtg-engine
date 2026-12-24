use crate::helpers::*;
use crate::ids::ELVISH_RECLAIMER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Elvish Reclaimer: This creature gets +2/+2 as long as there are three or more land cards in your graveyard.
// {2}, {T}, Sacrifice a land: Search your library for a land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_RECLAIMER,
        "Elvish Reclaimer",
        "{G}",
        &["Elf", "Warrior"],
        1,
        2,
    )
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own().with_type(Land)),
            n: 3,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(Land).you_control()),
            ],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().with_type(Land),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        )
        .with_text("{2}, {T}, Sacrifice a land: Search your library for a land card, put it onto the battlefield tapped, then shuffle."),
    )
}
