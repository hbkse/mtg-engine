use crate::ids::VECTIS_DOMINATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vectis Dominator: {T}: Tap target creature unless its controller pays 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VECTIS_DOMINATOR,
        "Vectis Dominator",
        "{1}{W}{B}",
        &["Human", "Wizard"],
        0,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Life {
                    amount: Amount::Fixed(2),
                },
                then: None,
                otherwise: Some(Box::new(Effect::Tap(Objects::Target(0)))),
            },
        )
        .with_text("{T}: Tap target creature unless its controller pays 2 life."),
    )
}
