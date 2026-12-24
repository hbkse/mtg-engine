use crate::ids::POWER_SINK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Power Sink: Counter target spell unless its controller pays {X}. If that player doesn't, they tap all lands with mana abilities they control and lose all unspent mana.
pub fn card() -> CardDefinition {
    CardDefinition::instant(POWER_SINK, "Power Sink", "{X}{U}").spell(
        vec![TargetSpec::spell()],
        // Rule 118.12: {X} is this spell's X.
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount { amount: Amount::X },
            then: None,
            otherwise: Some(Box::new(Effect::seq(vec![
                Effect::counter(0),
                // Rule 605.1a: lands with mana abilities.
                Effect::Tap(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .with_mana_ability()
                        .controlled_by_target_or_its_controller(0),
                )),
                // Rule 106.4.
                Effect::LoseUnspentMana(PlayerRef::ControllerOfTarget(0)),
            ]))),
        },
    )
}
