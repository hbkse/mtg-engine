use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::INFUSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Infuse: Untap target artifact, creature, or land.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFUSE, "Infuse", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Creature,
            CardType::Land,
        ]))],
        then_draw_next_upkeep(Effect::Untap(Objects::Target(0))),
    )
}
