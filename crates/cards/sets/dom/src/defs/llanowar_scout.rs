use crate::ids::LLANOWAR_SCOUT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Llanowar Scout: {T}: You may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_SCOUT,
        "Llanowar Scout",
        "{1}{G}",
        &["Elf", "Scout"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{T}: You may put a land card from your hand onto the battlefield."),
    )
}
