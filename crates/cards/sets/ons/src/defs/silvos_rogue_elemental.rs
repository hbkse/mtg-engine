use crate::helpers::*;
use crate::ids::SILVOS_ROGUE_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Silvos, Rogue Elemental: Trample
// {G}: Regenerate Silvos.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVOS_ROGUE_ELEMENTAL,
        "Silvos, Rogue Elemental",
        "{3}{G}{G}{G}",
        &["Elemental"],
        8,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{G}: Regenerate Silvos."),
    )
}
