use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::LIGHTNING_BLOW;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lightning Blow: Target creature gains first strike until end of turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHTNING_BLOW, "Lightning Blow", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        then_draw_next_upkeep(Effect::gain_keyword(
            Objects::Target(0),
            Keyword::FirstStrike,
        )),
    )
}
