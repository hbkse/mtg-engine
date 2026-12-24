use crate::helpers::*;
use crate::ids::DAUNTLESS_ESCORT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dauntless Escort: Sacrifice this creature: Creatures you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTLESS_ESCORT,
        "Dauntless Escort",
        "{1}{G}{W}",
        &["Rhino", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::Keyword(Keyword::Indestructible),
            ),
        )
        .with_text(
            "Sacrifice this creature: Creatures you control gain indestructible until end of turn.",
        ),
    )
}
