use crate::helpers::*;
use crate::ids::ARMIX_FILIGREE_THRASHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Armix, Filigree Thrasher: Whenever Armix attacks, you may discard a card. When you do, target creature defending player controls gets -X/-X until end of turn, where X is the number of artifacts you control plus the number of artifact cards in your graveyard.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    // -(artifacts you control) - (artifact cards in your graveyard).
    let minus_x = Amount::Minus(
        Box::new(Amount::Scaled(Box::new(artifacts_you_control()), -1)),
        Box::new(count(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Artifact),
        )),
    );
    CardDefinition::creature(
        ARMIX_FILIGREE_THRASHER,
        "Armix, Filigree Thrasher",
        "{2}{B}",
        &["Golem"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .also_type(CardType::Artifact)
    .with_ability(
        // Rule 603.12: the reflexive trigger chooses its target once the
        // card is discarded.
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                effect: Box::new(Effect::Pump {
                    what: Objects::Target(0),
                    power: minus_x.clone(),
                    toughness: minus_x,
                }),
            })),
            otherwise: None,
        })
        .with_text("Whenever Armix attacks, you may discard a card. When you do, target creature defending player controls gets -X/-X until end of turn, where X is the number of artifacts you control plus the number of artifact cards in your graveyard."),
    )
}
