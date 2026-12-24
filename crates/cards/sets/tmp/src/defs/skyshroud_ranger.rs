use crate::ids::SKYSHROUD_RANGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Skyshroud Ranger: {T}: You may put a land card from your hand onto the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_RANGER,
        "Skyshroud Ranger",
        "{G}",
        &["Elf", "Ranger"],
        1,
        1,
    )
    .with_ability(
        // Rule 305.4: putting a land onto the battlefield isn't playing it.
        Ability::activated_sorcery(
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
        .with_text("{T}: You may put a land card from your hand onto the battlefield. Activate only as a sorcery."),
    )
}
