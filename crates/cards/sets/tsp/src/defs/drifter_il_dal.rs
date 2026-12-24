use crate::helpers::*;
use crate::ids::DRIFTER_IL_DAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Drifter il-Dal: Shadow (This creature can block or be blocked by only creatures with shadow.)
// At the beginning of your upkeep, sacrifice this creature unless you pay {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRIFTER_IL_DAL,
        "Drifter il-Dal",
        "{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{U}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {U}."),
    )
}
