use crate::helpers::*;
use crate::ids::YAWGMOTH_THRAN_PHYSICIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Yawgmoth, Thran Physician: Protection from Humans
// Pay 1 life, Sacrifice another creature: Put a -1/-1 counter on up to one target creature and draw a card.
// {B}{B}, Discard a card: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAWGMOTH_THRAN_PHYSICIAN,
        "Yawgmoth, Thran Physician",
        "{2}{B}{B}",
        &["Human", "Cleric"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Human"),
    ))
    .with_ability(
        Ability::activated(
            vec![
                Cost::PayLife(1),
                Cost::SacrificeMatching(ObjectFilter::creature().other()),
            ],
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
                Effect::draw(1),
            ]),
        )
        .with_text("Pay 1 life, Sacrifice another creature: Put a -1/-1 counter on up to one target creature and draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}"), Cost::DiscardCard],
            vec![],
            Effect::Proliferate,
        )
        .with_text("{B}{B}, Discard a card: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
