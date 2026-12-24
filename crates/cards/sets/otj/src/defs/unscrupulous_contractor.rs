use crate::helpers::*;
use crate::ids::UNSCRUPULOUS_CONTRACTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Unscrupulous Contractor: When this creature enters, you may sacrifice a creature. When you do, target player draws two cards and loses 2 life.
// Plot {2}{B} (You may pay {2}{B} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSCRUPULOUS_CONTRACTOR,
        "Unscrupulous Contractor",
        "{2}{B}",
        &["Human", "Assassin"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control(),
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::player()],
                effect: Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Target(0),
                        amount: Amount::Fixed(2),
                    },
                ])),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice a creature. When you do, target player draws two cards and loses 2 life."),
    )
    .with_ability(Ability::plot("{2}{B}"))
}
