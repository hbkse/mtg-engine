use crate::helpers::*;
use crate::ids::ORZHOV_CHARM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Orzhov Charm: Choose one —
// • Return target creature you control and all Auras you control attached to it to their owner's hand.
// • Destroy target creature and you lose life equal to its toughness.
// • Return target creature card with mana value 1 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORZHOV_CHARM, "Orzhov Charm", "{W}{B}").modal(vec![
        (
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Aura")
                        .you_control()
                        .with(Predicate::AttachedTo(Box::new(
                            ObjectFilter::creature().with(Predicate::IsTarget(0)),
                        ))),
                )),
                Effect::ReturnToHand(Objects::Target(0)),
            ]),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 608.2h: its toughness as it last existed.
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::at_least_zero(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Toughness,
                    }),
                },
            ]),
        ),
        (
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(1),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        ),
    ])
}
