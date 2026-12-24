use crate::ids::SAGES_ROW_DENIZEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sage's Row Denizen: Whenever another blue creature you control enters, target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGES_ROW_DENIZEN,
        "Sage's Row Denizen",
        "{2}{U}",
        &["Vedalken", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::creature()
                    .color(Color::Blue)
                    .you_control()
                    .other(),
            ),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text(
            "Whenever another blue creature you control enters, target player mills two cards.",
        ),
    )
}
