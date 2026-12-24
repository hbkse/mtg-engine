use crate::helpers::*;
use crate::ids::LABYRINTH_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Labyrinth Raptor: Menace
// Whenever a creature you control with menace becomes blocked, defending player sacrifices a creature of their choice that's blocking it.
// {B}{R}: Creatures you control with menace get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    let menacing = || creatures_you_control().with_keyword(Keyword::Menace);
    CardDefinition::creature(LABYRINTH_RAPTOR, "Labyrinth Raptor", "{B}{R}", &["Nightmare", "Dinosaur"], 2, 2)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: menacing(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                // Rule 509.1g: one blocking it.
                Effect::PlayerSacrifices {
                    player: PlayerRef::DefendingPlayer,
                    filter: ObjectFilter::creature().blocking(
                        ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering)),
                    ),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature you control with menace becomes blocked, defending player sacrifices a creature of their choice that's blocking it."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{B}{R}")],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(menacing()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{B}{R}: Creatures you control with menace get +1/+0 until end of turn."),
        )
}
