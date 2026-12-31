use crate::helpers::*;
use crate::ids::VOIDMAGE_PRODIGY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voidmage Prodigy: {U}{U}, Sacrifice a Wizard: Counter target spell.
// Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOIDMAGE_PRODIGY,
        "Voidmage Prodigy",
        "{U}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{U}{U}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Wizard").you_control()),
            ],
            vec![TargetSpec::spell()],
            Effect::counter(0),
        )
        .with_text("{U}{U}, Sacrifice a Wizard: Counter target spell."),
    )
    .with_ability(Ability::morph("{U}"))
}
