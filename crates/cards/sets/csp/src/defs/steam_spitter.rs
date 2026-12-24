use crate::helpers::*;
use crate::ids::STEAM_SPITTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Steam Spitter: Reach (This creature can block creatures with flying.)
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEAM_SPITTER, "Steam Spitter", "{4}{G}", &["Spider"], 1, 5)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
        )
}
