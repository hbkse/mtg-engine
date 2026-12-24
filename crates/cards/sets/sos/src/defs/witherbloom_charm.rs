use crate::ids::WITHERBLOOM_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Witherbloom Charm: Choose one —
// • You may sacrifice a permanent. If you do, draw two cards.
// • You gain 5 life.
// • Destroy target nonland permanent with mana value 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITHERBLOOM_CHARM, "Witherbloom Charm", "{B}{G}").modal(vec![
        (
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().you_control(),
                },
                then: Some(Box::new(Effect::draw(2))),
                otherwise: None,
            },
        ),
        (vec![], Effect::gain_life(5)),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(Land).max_mana_value(2),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
