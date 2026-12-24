use crate::helpers::*;
use crate::ids::BLIGHT_MAMBA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blight Mamba: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHT_MAMBA,
        "Blight Mamba",
        "{1}{G}",
        &["Phyrexian", "Snake"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{G}: Regenerate this creature."),
    )
}
