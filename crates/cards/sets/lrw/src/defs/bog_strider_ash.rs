use crate::helpers::*;
use crate::ids::BOG_STRIDER_ASH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bog-Strider Ash: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// Whenever a player casts a Goblin spell, you may pay {G}. If you do, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOG_STRIDER_ASH,
        "Bog-Strider Ash",
        "{3}{G}",
        &["Treefolk", "Shaman"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().subtype("Goblin")),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::gain_life(2))),
                otherwise: None,
            },
        )
        .with_text(
            "Whenever a player casts a Goblin spell, you may pay {G}. If you do, you gain 2 life.",
        ),
    )
}
