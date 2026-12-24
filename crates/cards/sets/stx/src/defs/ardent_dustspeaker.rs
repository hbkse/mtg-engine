use crate::helpers::*;
use crate::ids::ARDENT_DUSTSPEAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, LibraryPosition, Objects, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::ObjectFilter;

// Ardent Dustspeaker: Whenever this creature attacks, you may put an instant or sorcery card from your graveyard on the bottom of your library. If you do, exile the top two cards of your library. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARDENT_DUSTSPEAKER,
        "Ardent Dustspeaker",
        "{4}{R}",
        &["Minotaur", "Shaman"],
        3,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::ChooseObjects {
                add_to_chosen: false,
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[
                        mtg_engine_core::card::CardType::Instant,
                        mtg_engine_core::card::CardType::Sorcery,
                    ]),
                count: Amount::Fixed(1),
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::named("chosen"),
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::named("chosen"),
                        position: LibraryPosition::Bottom,
                    },
                    may_play_top(2, None, PlayUntil::EndOfTurn),
                ]),
            ),
        ]))
        .with_text("Whenever this creature attacks, you may put an instant or sorcery card from your graveyard on the bottom of your library. If you do, exile the top two cards of your library. You may play those cards this turn."),
    )
}
