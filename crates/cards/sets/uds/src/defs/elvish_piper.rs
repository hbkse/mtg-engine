use crate::helpers::*;
use crate::ids::ELVISH_PIPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Elvish Piper: {G}, {T}: You may put a creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_PIPER,
        "Elvish Piper",
        "{3}{G}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{G}, {T}: You may put a creature card from your hand onto the battlefield."),
    )
}
