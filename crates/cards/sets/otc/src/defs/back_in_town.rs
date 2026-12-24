use crate::helpers::*;
use crate::ids::BACK_IN_TOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Back in Town: Return X target outlaw creature cards from your graveyard to the battlefield. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BACK_IN_TOWN, "Back in Town", "{X}{2}{B}").spell(
        vec![
            // Rule 700.12.
            TargetSpec::object(creature_card_in_your_graveyard().with(outlaw())).exactly(Amount::X),
        ],
        Effect::put_onto_battlefield(Objects::EachTarget),
    )
}
