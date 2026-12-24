use crate::helpers::*;
use crate::ids::SLUDGE_STRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sludge Strider: Whenever another artifact you control enters or leaves the battlefield, you may pay {1}. If you do, target player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
            .other()
    };
    CardDefinition::creature(SLUDGE_STRIDER, "Sludge Strider", "{1}{W}{U}{B}", &["Insect"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::enters(artifacts()),
                    Trigger::leaves_battlefield(artifacts()),
                ]),
                vec![TargetSpec::player()],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        lose(1, PlayerRef::Target(0)),
                        Effect::gain_life(1),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever another artifact you control enters or leaves the battlefield, you may pay {1}. If you do, target player loses 1 life and you gain 1 life."),
        )
}
