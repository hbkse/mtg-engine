use crate::helpers::*;
use crate::ids::STAMPEDING_SEROW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;

// Stampeding Serow: Trample
// At the beginning of your upkeep, return a green creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STAMPEDING_SEROW, "Stampeding Serow", "{2}{G}{G}", &["Antelope", "Beast"], 5, 4)
.with_keywords(&[Keyword::Trample])
.with_ability(
        // Not targeted: the green creature is chosen as it resolves.
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    creatures_you_control().color(Color::Green),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("At the beginning of your upkeep, return a green creature you control to its owner's hand."),
    )
}
