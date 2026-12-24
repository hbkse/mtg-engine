use crate::ids::HAUNTING_VOYAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Haunting Voyage: Choose a creature type. Return up to two creature cards of that type from your graveyard to the battlefield. If this spell was foretold, return all creature cards of that type from your graveyard to the battlefield instead.
// Foretell {5}{B}{B} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    let of_that_type = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Creature)
            .chosen_type()
    };
    CardDefinition::sorcery(HAUNTING_VOYAGE, "Haunting Voyage", "{4}{B}{B}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                // Rule 702.143c: all of them if it was foretold.
                Effect::If {
                    condition: Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::spell().with(Predicate::WasForetold),
                    },
                    then: Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: of_that_type(),
                        min: u32::MAX,
                        max: u32::MAX,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }),
                    otherwise: Some(Box::new(Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: of_that_type(),
                        min: 0,
                        max: 2,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    })),
                },
            ]),
        )
        .with_ability(Ability::foretell("{5}{B}{B}"))
}
