use crate::ids::ESSENCE_BACKLASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Essence Backlash: Counter target creature spell. Essence Backlash deals damage equal to that spell's power to its controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESSENCE_BACKLASH, "Essence Backlash", "{2}{U}{R}").spell(
        vec![TargetSpec::creature_spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 608.2h: the spell's power as it last existed on the stack.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
