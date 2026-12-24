use crate::ids::BARKSHELL_BLESSING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Barkshell Blessing: Target creature gets +2/+2 until end of turn.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BARKSHELL_BLESSING, "Barkshell Blessing", "{G/W}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
        .with_ability(Ability::conspire())
}
