use crate::helpers::*;
use crate::ids::IRONHOOF_BOAR;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Haste, Trample},
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::TargetSpec;

// Ironhoof Boar: Trample, haste
// Channel — {1}{R}, Discard this card: Target creature gets +3/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRONHOOF_BOAR, "Ironhoof Boar", "{5}{R}", &["Boar"], 5, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Trample, Haste])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::DiscardThis],
                vec![TargetSpec::creature()],
                pump_and_grant(0, 3, 1, Trample),
            )
            .with_text("Channel — {1}{R}, Discard this card: Target creature gets +3/+1 and gains trample until end of turn."),
        )
}
