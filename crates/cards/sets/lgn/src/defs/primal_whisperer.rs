use crate::helpers::*;
use crate::ids::PRIMAL_WHISPERER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Primal Whisperer: This creature gets +2/+2 for each face-down creature on the battlefield.
// Morph {3}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMAL_WHISPERER,
        "Primal Whisperer",
        "{4}{G}",
        &["Elf", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Scaled(Box::new(count(ObjectFilter::creature().face_down(true))), 2),
        toughness: Amount::Scaled(Box::new(count(ObjectFilter::creature().face_down(true))), 2),
    }))
    .with_ability(Ability::morph("{3}{G}"))
}
