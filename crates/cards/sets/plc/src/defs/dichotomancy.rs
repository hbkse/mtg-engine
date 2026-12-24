use crate::ids::DICHOTOMANCY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec, Together};

// Dichotomancy: For each tapped nonland permanent target opponent controls, search that player's library for a card with the same name as that permanent. Put those cards onto the battlefield under your control, then that player shuffles.
// Suspend 3—{1}{U}{U} (Rather than cast this card from your hand, you may pay {1}{U}{U} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    let tapped = || {
        ObjectFilter::permanent()
            .not_type(CardType::Land)
            .tapped(true)
            .controlled_by_target(0)
    };
    CardDefinition::sorcery(DICHOTOMANCY, "Dichotomancy", "{7}{U}{U}")
        .spell(
            vec![TargetSpec::opponent()],
            // Rules 201.2, 701.23b: each card found shares its name with a
            // different tapped permanent; it may find fewer. You control what
            // enters; that player shuffles.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library().shares(SharedQuality::Name, tapped()),
                min: 0,
                max: 100,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![Together::EachSharesANameWithADifferent(Box::new(tapped()))],
            },
        )
        .suspend(3, "{1}{U}{U}")
}
