use crate::helpers::*;
use crate::ids::BREAK_ASUNDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Break Asunder: Destroy target artifact or enchantment.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BREAK_ASUNDER, "Break Asunder", "{2}{G}{G}")
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{2}"))
}
