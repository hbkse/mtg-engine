use crate::helpers::*;
use crate::ids::FORSAKE_THE_WORLDLY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Forsake the Worldly: Exile target artifact or enchantment.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORSAKE_THE_WORLDLY, "Forsake the Worldly", "{2}{W}")
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::exile(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{2}"))
}
