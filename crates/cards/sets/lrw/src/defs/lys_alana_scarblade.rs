use crate::helpers::*;
use crate::ids::LYS_ALANA_SCARBLADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lys Alana Scarblade: {T}, Discard an Elf card: Target creature gets -X/-X until end of turn, where X is the number of Elves you control.
pub fn card() -> CardDefinition {
    // Rule 109.2: any Elf permanent; counted as the ability resolves.
    let elves = || count(ObjectFilter::permanent().subtype("Elf").you_control());
    CardDefinition::creature(
        LYS_ALANA_SCARBLADE,
        "Lys Alana Scarblade",
        "{2}{B}",
        &["Elf", "Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::DiscardMatching(ObjectFilter::card_in_hand().subtype("Elf")),
            ],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: mtg_engine_core::effect::Objects::Target(0),
                power: Amount::Scaled(Box::new(elves()), -1),
                toughness: Amount::Scaled(Box::new(elves()), -1),
            },
        )
        .with_text("{T}, Discard an Elf card: Target creature gets -X/-X until end of turn, where X is the number of Elves you control."),
    )
}
