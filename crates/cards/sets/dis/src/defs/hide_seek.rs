use crate::ids::HIDE_SEEK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hide // Seek
// Hide ({R}{W}, Instant): Put target artifact or enchantment on the bottom of its owner's library.
// Seek ({W}{B}, Instant): Search target opponent's library for a card and exile it. You gain life equal to its mana value. Then that player shuffles.
pub fn card() -> CardDefinition {
    let id = HIDE_SEEK;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Hide", "{R}{W}").spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        ),
        CardDefinition::instant(id, "Seek", "{W}{B}").spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                // Rule 701.23d: a search for any card must find one.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::LibraryOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                }
                .named("taken"),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::named("taken"),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        ),
    )
}
