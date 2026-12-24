use crate::helpers::*;
use crate::ids::LOXODON_HIERARCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Loxodon Hierarch: When this creature enters, you gain 4 life.
// {G}{W}, Sacrifice this creature: Regenerate each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_HIERARCH,
        "Loxodon Hierarch",
        "{2}{G}{W}",
        &["Elephant", "Cleric"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::regenerate(Objects::Matching(creatures_you_control())),
        )
        .with_text("{G}{W}, Sacrifice this creature: Regenerate each creature you control."),
    )
}
