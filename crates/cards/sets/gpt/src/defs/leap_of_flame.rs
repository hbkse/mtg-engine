use crate::ids::LEAP_OF_FLAME;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leap of Flame: Replicate {U}{R} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Target creature gets +1/+0 and gains flying and first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEAP_OF_FLAME, "Leap of Flame", "{U}{R}")
        .with_ability(Ability::replicate("{U}{R}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ]),
        )
}
