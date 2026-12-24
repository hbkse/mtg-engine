use crate::helpers::*;
use crate::ids::DEMON_OF_DARK_SCHEMES;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Demon of Dark Schemes: Flying
// When this creature enters, all other creatures get -2/-2 until end of turn.
// Whenever another creature dies, you get {E} (an energy counter).
// {2}{B}, Pay {E}{E}{E}{E}: Put target creature card from a graveyard onto the battlefield tapped under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMON_OF_DARK_SCHEMES,
        "Demon of Dark Schemes",
        "{3}{B}{B}{B}",
        &["Demon"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature().other()),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-2),
        })
        .with_text("When this creature enters, all other creatures get -2/-2 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::energy(PlayerRef::Controller, 1),
        )
        .with_text("Whenever another creature dies, you get {E} (an energy counter)."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::PayEnergy(4)],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        )
        .with_text("{2}{B}, Pay {E}{E}{E}{E}: Put target creature card from a graveyard onto the battlefield tapped under your control."),
    )
}
