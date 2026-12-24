use crate::helpers::*;
use crate::ids::KAMI_OF_THE_TENDED_GARDEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;

// Kami of the Tended Garden: At the beginning of your upkeep, sacrifice this creature unless you pay {G}.
// Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_THE_TENDED_GARDEN,
        "Kami of the Tended Garden",
        "{3}{G}",
        &["Spirit"],
        4,
        4,
    )
    .with_ability(Ability::soulshift(3))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Sacrifice {
                    what: Objects::This,
                    player: None,
                })),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {G}."),
    )
}
