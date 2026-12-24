use crate::helpers::*;
use crate::ids::CARRION_GRUB;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Carrion Grub: This creature gets +X/+0, where X is the greatest power among creature cards in your graveyard.
// When this creature enters, mill four cards. (Put the top four cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRION_GRUB, "Carrion Grub", "{3}{B}", &["Insect"], 0, 5)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::at_least_zero(Amount::Aggregate {
                over: Objects::Matching(creature_card_in_your_graveyard()),
                what: Aggregate::GreatestPower,
            }),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::when_enters(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            })
            .with_text("When this creature enters, mill four cards."),
        )
}
