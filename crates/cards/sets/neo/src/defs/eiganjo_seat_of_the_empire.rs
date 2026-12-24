use crate::helpers::*;
use crate::ids::EIGANJO_SEAT_OF_THE_EMPIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eiganjo, Seat of the Empire: {T}: Add {W}.
// Channel — {2}{W}, Discard this card: It deals 4 damage to target attacking or blocking creature. This ability costs {1} less to activate for each legendary creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(EIGANJO_SEAT_OF_THE_EMPIRE, "Eiganjo, Seat of the Empire")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(legendary_channel(
            "{2}{W}",
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            // The discarded card is the source (last known information).
            Effect::DealDamage {
                from: Objects::This,
                to: mtg_engine_core::effect::DamageTo::Target(0),
                amount: mtg_engine_core::effect::Amount::Fixed(4),
            },
            "Channel — {2}{W}, Discard this card: It deals 4 damage to target attacking or blocking creature. This ability costs {1} less to activate for each legendary creature you control.",
        ))
}
