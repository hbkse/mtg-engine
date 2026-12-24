use crate::helpers::*;
use crate::ids::GOBLIN_WIZARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Goblin Wizard: {T}: You may put a Goblin permanent card from your hand onto the battlefield.
// {R}: Target Goblin gains protection from white until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_WIZARD,
        "Goblin Wizard",
        "{2}{R}{R}",
        &["Goblin", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: permanent_card(FilterZone::Hand).subtype("Goblin"),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{T}: You may put a Goblin permanent card from your hand onto the battlefield."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Goblin"),
            )],
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::White)),
            ),
        )
        .with_text("{R}: Target Goblin gains protection from white until end of turn."),
    )
}
