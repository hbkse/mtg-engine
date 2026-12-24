use crate::helpers::all_colors;
use crate::ids::STADIUM_VENDORS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};

// Stadium Vendors: When this creature enters, choose a player. That player adds two mana of any one color they choose.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STADIUM_VENDORS,
        "Stadium Vendors",
        "{3}{R}",
        &["Goblin"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::ChoiceOf(vec![
            // Rule 106.4: that player chooses the color and gets the mana.
            that_player_adds(PlayerRef::Controller),
            that_player_adds(PlayerRef::EachOpponent),
        ]))
        .with_text("When this creature enters, choose a player. That player adds two mana of any one color they choose."),
    )
}

fn that_player_adds(player: PlayerRef) -> Effect {
    Effect::ForEachPlayer {
        players: player,
        effect: Box::new(Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 2,
        })),
    }
}
