use crate::helpers::*;
use crate::ids::GENASI_ENFORCERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Genasi Enforcers: Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// {1}{R}: Creatures you control named Genasi Enforcers get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENASI_ENFORCERS,
        "Genasi Enforcers",
        "{1}{R}",
        &["Elemental", "Shaman"],
        1,
        3,
    )
    .with_ability(Ability::myriad())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::pump(
                Objects::Matching(creatures_you_control().named("Genasi Enforcers")),
                1,
                0,
            ),
        )
        .with_text(
            "{1}{R}: Creatures you control named Genasi Enforcers get +1/+0 until end of turn.",
        ),
    )
}
