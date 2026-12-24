use crate::ids::WALL_OF_BLOOD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wall of Blood: Defender (This creature can't attack.)
// Pay 1 life: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_BLOOD, "Wall of Blood", "{2}{B}", &["Wall"], 0, 2)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(vec![Cost::PayLife(1)], vec![], Effect::pump_self(1, 1))
                .with_text("Pay 1 life: This creature gets +1/+1 until end of turn."),
        )
}
