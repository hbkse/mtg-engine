use crate::ids::DEVOUR_IN_SHADOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Devour in Shadow: Destroy target creature. It can't be regenerated. You lose life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEVOUR_IN_SHADOW, "Devour in Shadow", "{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            },
        ]),
    )
}
