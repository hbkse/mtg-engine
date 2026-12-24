use crate::helpers::*;
use crate::ids::DEBRIS_FIELD_CRUSHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Debris Field Crusher: When this Spacecraft enters, it deals 3 damage to any target.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying
// {1}{R}: This Spacecraft gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEBRIS_FIELD_CRUSHER, "Debris Field Crusher", "{4}{R}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(1, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("When this Spacecraft enters, it deals 3 damage to any target."),
        )
        .with_ability(Ability::station())
        // The pump's line follows "8+ | Flying", so it is part of that
        // striation (rule 722.4).
        .station_symbol(
            8,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
                    .with_text("{1}{R}: This Spacecraft gets +2/+0 until end of turn."),
            ],
            true,
        )
}
