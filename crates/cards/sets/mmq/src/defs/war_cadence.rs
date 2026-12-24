use crate::helpers::*;
use crate::ids::WAR_CADENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// War Cadence: {X}{R}: This turn, creatures can't block unless their controller pays {X} for each blocking creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAR_CADENCE, "War Cadence", "{2}{R}").with_ability(
    Ability::activated(vec![mana("{X}{R}")], vec![],
        // A rule for the turn, so creatures that arrive later have it too
        // (rule 611.2c); X is the one announced.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::cost_to_block(ObjectFilter::creature(), cost("{X}")).with_x_is(Amount::X))]))
    .with_text("{X}{R}: This turn, creatures can't block unless their controller pays {X} for each blocking creature they control."))
}
