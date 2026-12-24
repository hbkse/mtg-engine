use crate::helpers::*;
use crate::ids::FEAR_OF_DEATH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fear of Death: Enchant creature
// When this Aura enters, mill two cards. (Put the top two cards of your library into your graveyard.)
// Enchanted creature gets -X/-0, where X is the number of cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FEAR_OF_DEATH,
        "Fear of Death",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(2),
        })
        .with_text("When this Aura enters, mill two cards."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Scaled(
            Box::new(count(ObjectFilter::card_in_graveyard().you_control())),
            -1,
        ),
        toughness: Amount::Fixed(0),
    }))
}
