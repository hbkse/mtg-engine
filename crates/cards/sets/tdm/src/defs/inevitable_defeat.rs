use crate::helpers::*;
use crate::ids::INEVITABLE_DEFEAT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inevitable Defeat: This spell can't be countered.
// Exile target nonland permanent. Its controller loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INEVITABLE_DEFEAT, "Inevitable Defeat", "{1}{R}{W}{B}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                lose(3, PlayerRef::ControllerOfTarget(0)),
                Effect::gain_life(3),
            ]),
        )
}
