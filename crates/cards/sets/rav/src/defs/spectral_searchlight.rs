use crate::helpers::*;
use crate::ids::SPECTRAL_SEARCHLIGHT;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};

// Spectral Searchlight: {T}: Choose a player. That player adds one mana of any color they choose.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPECTRAL_SEARCHLIGHT, "Spectral Searchlight", "{3}").with_ability(
        // Rules 605.3a / 106.4: the mana goes to the player chosen as it's
        // activated, who chooses its color.
        mana_ability(
            vec![Cost::Tap],
            Effect::ForEachPlayer {
                players: PlayerRef::ChosenForManaAbility,
                effect: Box::new(Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                })),
            },
        ),
    )
}
