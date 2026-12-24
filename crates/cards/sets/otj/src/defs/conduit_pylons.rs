use crate::helpers::*;
use crate::ids::CONDUIT_PYLONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// Conduit Pylons: When this land enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(CONDUIT_PYLONS, "Conduit Pylons")
        .with_subtypes(&["Desert"])
        .with_ability(
            Ability::when_enters(Effect::surveil(1)).with_text(
                "When this land enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)",
            ),
        )
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(mtg_engine_core::effect::ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            }),
        ))
}
