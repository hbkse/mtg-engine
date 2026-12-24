use crate::helpers::*;
use crate::ids::CABAL_INITIATE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cabal Initiate: Discard a card: This creature gains lifelink until end of turn.
// Threshold — This creature gets +1/+2 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CABAL_INITIATE,
        "Cabal Initiate",
        "{1}{B}",
        &["Human", "Warlock"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Lifelink),
        )
        .with_text("Discard a card: This creature gains lifelink until end of turn."),
    )
    .with_ability(self_static(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(2),
        },
    ))
}
