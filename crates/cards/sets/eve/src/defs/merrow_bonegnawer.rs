use crate::ids::MERROW_BONEGNAWER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Merrow Bonegnawer: {T}: Target player exiles a card from their graveyard.
// Whenever you cast a black spell, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERROW_BONEGNAWER,
        "Merrow Bonegnawer",
        "{B}",
        &["Merfolk", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            // The targeted player chooses which card to exile.
            Effect::ChooseCards {
                chooser: PlayerRef::Target(0),
                from: CardSource::GraveyardOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_graveyard(),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("{T}: Target player exiles a card from their graveyard."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Black)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you cast a black spell, you may untap this creature."),
    )
}
