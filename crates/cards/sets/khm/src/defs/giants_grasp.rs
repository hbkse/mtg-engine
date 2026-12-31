use crate::helpers::*;
use crate::ids::GIANTS_GRASP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Giant's Grasp: Enchant Giant you control
// When this Aura enters, gain control of target nonland permanent for as long as this Aura remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIANTS_GRASP,
        "Giant's Grasp",
        "{2}{U}{U}",
        ObjectFilter::permanent().subtype("Giant").you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    // `ForAsLongAs` replaces the "until end of turn" duration.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this Aura enters, gain control of target nonland permanent for as long as this Aura remains on the battlefield."),
    )
}
