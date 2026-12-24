use crate::ids::INVOKE_THE_FIREMIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Invoke the Firemind: Choose one —
// • Draw X cards.
// • Invoke the Firemind deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INVOKE_THE_FIREMIND, "Invoke the Firemind", "{X}{U}{U}{R}").modal(vec![
        (
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        ),
        (
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        ),
    ])
}
