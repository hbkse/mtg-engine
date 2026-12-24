use crate::ids::REAP_INTELLECT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, TargetSpec};

// Reap Intellect: Target opponent reveals their hand. You choose up to X nonland cards from it and exile them. For each card exiled this way, search that player's graveyard, hand, and library for any number of cards with the same name as that card and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(REAP_INTELLECT, "Reap Intellect", "{X}{2}{U}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(their_hand())),
            // "Up to X nonland cards", chosen by you; they're exiled with
            // this spell (rule 607.2a).
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: their_hand().not_type(CardType::Land),
                count: Amount::X,
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")).named("exiled"),
            Effect::exiled_with(Objects::named("exiled"), Objects::This),
            // With nothing exiled from the hand, there's no search.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::ExiledWithThis,
                        what: Aggregate::Count,
                    },
                    n: 1,
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(PlayerRef::Target(0)),
                        CardSource::HandOf(PlayerRef::Target(0)),
                        CardSource::LibraryOf(PlayerRef::Target(0)),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).shares(
                        SharedQuality::Name,
                        ObjectFilter::card_in_exile().exiled_with_source(),
                    ),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ),
        ]),
    )
}
