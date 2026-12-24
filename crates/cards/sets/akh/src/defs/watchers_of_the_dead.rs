use crate::ids::WATCHERS_OF_THE_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Watchers of the Dead: Exile this creature: Each opponent chooses two cards in their graveyard and exiles the rest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WATCHERS_OF_THE_DEAD, "Watchers of the Dead", "{2}", &["Cat"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::ExileThis],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            add_to_chosen: false,
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::card_in_graveyard()
                                .owned_by(ControllerFilter::ThatPlayer),
                            count: Amount::Fixed(2),
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }.named("chosen"),
                        Effect::exile(Objects::Matching(
                            ObjectFilter::card_in_graveyard()
                                .owned_by(ControllerFilter::ThatPlayer)
                                .with(Predicate::Not(Box::new(Predicate::Is(Objects::named("chosen"))))),
                        )),
                    ])),
                },
            )
            .with_text("Exile this creature: Each opponent chooses two cards in their graveyard and exiles the rest."),
        )
}
