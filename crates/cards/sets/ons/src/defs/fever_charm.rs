use crate::helpers::*;
use crate::ids::FEVER_CHARM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fever Charm: Choose one —
// • Target creature gains haste until end of turn.
// • Target creature gets +2/+0 until end of turn.
// • Fever Charm deals 3 damage to target Wizard creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEVER_CHARM, "Fever Charm", "{R}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, 2, 0)),
        (
            vec![TargetSpec::object(creatures_of_type("Wizard"))],
            Effect::damage(3, 0),
        ),
    ])
}
