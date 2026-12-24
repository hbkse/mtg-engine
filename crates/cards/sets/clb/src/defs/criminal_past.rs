use crate::helpers::*;
use crate::ids::CRIMINAL_PAST;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Criminal Past: Commander creatures you own have menace and "This creature gets +X/+0, where X is the number of creature cards in your graveyard." (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    background(CRIMINAL_PAST, "Criminal Past", "{2}{B}")
        .with_ability(Ability::grant(
            commander_creatures_you_own(),
            Keyword::Menace,
        ))
        // "Your graveyard" is the graveyard of the creature's controller.
        .with_ability(commander_creatures_have(Ability::Static(
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: count(creature_card_in_your_graveyard()),
                toughness: Amount::Fixed(0),
            },
        )))
}
