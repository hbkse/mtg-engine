use crate::helpers::*;
use crate::ids::FIREBRAND_RANGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Firebrand Ranger: {G}, {T}: You may put a basic land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREBRAND_RANGER,
        "Firebrand Ranger",
        "{1}{R}",
        &["Human", "Soldier", "Ranger"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{G}, {T}: You may put a basic land card from your hand onto the battlefield."),
    )
}
