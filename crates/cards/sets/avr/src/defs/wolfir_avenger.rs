use crate::helpers::*;
use crate::ids::WOLFIR_AVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wolfir Avenger: Flash (You may cast this spell any time you could cast an instant.)
// {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLFIR_AVENGER,
        "Wolfir Avenger",
        "{1}{G}{G}",
        &["Wolf", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{G}: Regenerate this creature."),
    )
}
