use crate::helpers::*;
use crate::ids::SYR_KONRAD_THE_GRIM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Syr Konrad, the Grim: Whenever another creature dies, or a creature card is put into a graveyard from anywhere other than the battlefield, or a creature card leaves your graveyard, Syr Konrad deals 1 damage to each opponent.
// {1}{B}: Each player mills a card. (They each put the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    let creature_card = || ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature);
    CardDefinition::creature(
        SYR_KONRAD_THE_GRIM,
        "Syr Konrad, the Grim",
        "{3}{B}{B}",
        &["Human", "Knight"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::dies(ObjectFilter::creature().other()),
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .without(EventPredicate::From(FilterZone::Battlefield))
                        .object(creature_card()),
                ),
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Graveyard)
                        .object(creature_card().owned_by(ControllerFilter::You)),
                ),
            ]),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever another creature dies, or a creature card is put into a graveyard from anywhere other than the battlefield, or a creature card leaves your graveyard, Syr Konrad deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{1}{B}: Each player mills a card."),
    )
}
