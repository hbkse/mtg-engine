use crate::ids::AWE_FOR_THE_GUILDS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Awe for the Guilds: Monocolored creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AWE_FOR_THE_GUILDS, "Awe for the Guilds", "{2}{R}").spell(
        vec![],
        // Rules 611.2c, 509.1b: covers creatures that arrive later too, judged as blockers are declared.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().monocolored(),
            restriction: Restriction::CantBlock,
        })]),
    )
}
