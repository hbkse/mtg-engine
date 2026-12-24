use crate::helpers::*;
use crate::ids::ESGAROTH_GARRISON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Esgaroth Garrison: Esgaroth Garrison's power is equal to the number of creatures you control.
// When this creature enters, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESGAROTH_GARRISON,
        "Esgaroth Garrison",
        "{4}{W}",
        &["Human", "Soldier"],
        0,
        5,
    )
    .star_pt(true, false)
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: count(creatures_you_control()),
        toughness: Amount::Fixed(5),
    }))
    .with_ability(Ability::when_enters(Effect::recruit()).with_text(
        "When this creature enters, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)",
    ))
}
