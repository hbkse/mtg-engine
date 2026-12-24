use crate::helpers::*;
use crate::ids::NISSA_WORLDSOUL_SPEAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Nissa, Worldsoul Speaker: Landfall — Whenever a land you control enters, you get {E}{E} (two energy counters).
// You may pay eight {E} rather than pay the mana cost for permanent spells you cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NISSA_WORLDSOUL_SPEAKER,
        "Nissa, Worldsoul Speaker",
        "{3}{G}",
        &["Elf", "Druid"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::energy(PlayerRef::Controller, 2)).with_text(
            "Landfall — Whenever a land you control enters, you get {E}{E} (two energy counters).",
        ),
    )
    // Rules 118.9, 107.14: an alternative cost with no mana, from wherever
    // the spell is cast.
    .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
        as_though_flash: false,
        spells: permanent_card(FilterZone::Any),
        cost: ManaCost::default(),
        once_each_turn: false,
        casters: Who::You,
        x_is: None,
        other: vec![Cost::PayEnergy(8)],
    }))
}
