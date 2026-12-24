use crate::helpers::*;
use crate::ids::INDUCE_PARANOIA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Induce Paranoia: Counter target spell. If {B} was spent to cast this spell, that spell's controller mills X cards, where X is the spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INDUCE_PARANOIA, "Induce Paranoia", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::when(
                spent(ManaType::Black),
                Effect::Mill {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ),
        ]),
    )
}
