use crate::helpers::*;
use crate::ids::QUANDRIX_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quandrix Charm: Choose one —
// • Counter target spell unless its controller pays {2}.
// • Destroy target enchantment.
// • Target creature has base power and toughness 5/5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(QUANDRIX_CHARM, "Quandrix Charm", "{G}{U}").modal(vec![
        (
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Fixed(5),
                Amount::Fixed(5),
                true,
            ),
        ),
    ])
}
