use crate::helpers::*;
use crate::ids::TORI_DAVENANT_FURY_RIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Tori D'Avenant, Fury Rider: Vigilance, trample
// Whenever Tori D'Avenant attacks, all other attacking creatures you control get +1/+1 until end of turn. Other red attacking creatures you control gain trample until end of turn. Untap each other white attacking creature you control.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().attacking().other();
    CardDefinition::creature(
        TORI_DAVENANT_FURY_RIDER,
        "Tori D'Avenant, Fury Rider",
        "{1}{R}{R}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(others()),
                power: 1.into(),
                toughness: 1.into(),
            },
            Effect::gain_keyword(
                Objects::Matching(others().color(Color::Red)),
                Keyword::Trample,
            ),
            Effect::Untap(Objects::Matching(others().color(Color::White))),
        ]))
        .with_text("Whenever Tori D'Avenant attacks, all other attacking creatures you control get +1/+1 until end of turn. Other red attacking creatures you control gain trample until end of turn. Untap each other white attacking creature you control."),
    )
}
