use crate::ids::OVERWHELMING_INTELLECT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Overwhelming Intellect: Counter target creature spell. Draw cards equal to that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        OVERWHELMING_INTELLECT,
        "Overwhelming Intellect",
        "{4}{U}{U}",
    )
    .spell(
        vec![TargetSpec::creature_spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
