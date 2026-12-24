use crate::helpers::*;
use crate::ids::KARONAS_ZEALOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Karona's Zealot: Morph {3}{W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, all damage that would be dealt to it this turn is dealt to target creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARONAS_ZEALOT,
        "Karona's Zealot",
        "{4}{W}",
        &["Human", "Cleric"],
        2,
        5,
    )
    .with_ability(Ability::morph("{3}{W}{W}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
            .redirect_to(DamageTo::Target(0))
            .effect(),
        "When this creature is turned face up, all damage that would be dealt to it this turn is dealt to target creature instead.",
    ))
}
