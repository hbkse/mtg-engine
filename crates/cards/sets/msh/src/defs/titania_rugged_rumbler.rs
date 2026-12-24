use crate::ids::TITANIA_RUGGED_RUMBLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Titania, Rugged Rumbler: As an additional cost to cast this spell, discard a card or pay {2}.
// Ward—Discard a card or pay {2}. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player discards a card or pays {2}.)
pub fn card() -> CardDefinition {
    let two = || ManaCost::parse("{2}").unwrap();
    CardDefinition::creature(
        TITANIA_RUGGED_RUMBLER,
        "Titania, Rugged Rumbler",
        "{2}{B/G}",
        &["Human", "Villain"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::AdditionalCost(Cost::DiscardOrPay {
        filter: ObjectFilter::card_in_hand(),
        mana: two(),
    }))
    .with_ability(Ability::ward_with(
        ResolutionCost::OneOf(vec![
            ResolutionCost::Discard { count: 1 },
            ResolutionCost::Mana {
                mana: two(),
                life: 0,
            },
        ]),
        "Discard a card or pay {2}.",
    ))
}
