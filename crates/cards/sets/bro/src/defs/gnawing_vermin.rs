use crate::helpers::*;
use crate::ids::GNAWING_VERMIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Gnawing Vermin: When this creature enters, target player mills two cards.
// When this creature dies, target creature you don't control gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GNAWING_VERMIN, "Gnawing Vermin", "{B}", &["Rat"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            )
            .with_text("When this creature enters, target player mills two cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::pump(0, -1, -1),
            )
            .with_text("When this creature dies, target creature you don't control gets -1/-1 until end of turn."),
        )
}
