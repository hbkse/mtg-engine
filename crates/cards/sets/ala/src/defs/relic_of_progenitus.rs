use crate::helpers::*;
use crate::ids::RELIC_OF_PROGENITUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Relic of Progenitus: {T}: Target player exiles a card from their graveyard.
// {1}, Exile this artifact: Exile all graveyards. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RELIC_OF_PROGENITUS, "Relic of Progenitus", "{1}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Target(0),
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard(),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Exile,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }),
                },
            )
            .with_text("{T}: Target player exiles a card from their graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::ExileThis],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard())),
                    Effect::draw(1),
                ]),
            )
            .with_text("{1}, Exile this artifact: Exile all graveyards. Draw a card."),
        )
}
