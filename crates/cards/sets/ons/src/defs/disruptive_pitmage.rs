use crate::helpers::*;
use crate::ids::DISRUPTIVE_PITMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Disruptive Pitmage: {T}: Counter target spell unless its controller pays {1}.
// Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISRUPTIVE_PITMAGE,
        "Disruptive Pitmage",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::spell()],
            counter_unless_pays(ResolutionCost::Mana {
                mana: cost("{1}"),
                life: 0,
            }),
        )
        .with_text("{T}: Counter target spell unless its controller pays {1}."),
    )
    .with_ability(Ability::morph("{U}"))
}
