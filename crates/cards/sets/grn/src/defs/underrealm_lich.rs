use crate::ids::UNDERREALM_LICH;
use mtg_engine_core::ability::{
    Ability, Cost, Instead, Keyword::Indestructible, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Underrealm Lich: If you would draw a card, instead look at the top three cards of your library, then put one into your hand and the rest into your graveyard.
// Pay 4 life: This creature gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERREALM_LICH,
        "Underrealm Lich",
        "{3}{B}{G}",
        &["Zombie", "Elf", "Shaman"],
        4,
        3,
    )
    // Rule 614.11: a replacement of a draw.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        })),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(4)],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("Pay 4 life: This creature gains indestructible until end of turn. Tap it."),
    )
}
