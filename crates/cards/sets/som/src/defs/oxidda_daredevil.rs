use crate::ids::OXIDDA_DAREDEVIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Oxidda Daredevil: Sacrifice an artifact: This creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OXIDDA_DAREDEVIL,
        "Oxidda Daredevil",
        "{1}{R}",
        &["Goblin", "Artificer"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text("Sacrifice an artifact: This creature gains haste until end of turn."),
    )
}
