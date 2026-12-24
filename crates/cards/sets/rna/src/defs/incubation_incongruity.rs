use crate::helpers::*;
use crate::ids::INCUBATION_INCONGRUITY;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Incubation // Incongruity
// Incubation ({G/U}, Sorcery): Look at the top five cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Incongruity ({1}{G}{U}, Instant): Exile target creature. That creature's controller creates a 3/3 green Frog Lizard creature token.
pub fn card() -> CardDefinition {
    let id = INCUBATION_INCONGRUITY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Incubation", "{G/U}").spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ),
        CardDefinition::instant(id, "Incongruity", "{1}{G}{U}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("rna", token_ids::FROG_LIZARD),
                    Amount::Fixed(1),
                ),
            ]),
        ),
    )
}
