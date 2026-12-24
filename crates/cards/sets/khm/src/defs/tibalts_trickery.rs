use crate::ids::TIBALTS_TRICKERY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ExileUntil, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Tibalt's Trickery: Counter target spell. Choose 1, 2, or 3 at random. Its controller mills that many cards, then exiles cards from the top of their library until they exile a nonland card with a different name than that spell. They may cast that card without paying its mana cost. Then they put the exiled cards on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    let its_controller = || PlayerRef::ControllerOfTarget(0);
    // "A nonland card with a different name than that spell" (rule 201.2c;
    // the spell as it last existed, 608.2h).
    let different = || {
        ObjectFilter::in_zone(FilterZone::Any)
            .not_type(CardType::Land)
            .with(Predicate::DifferentNameFrom(Box::new(
                ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
            )))
    };
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::instant(TIBALTS_TRICKERY, "Tibalt's Trickery", "{1}{R}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Nobody chooses the number (state.rng).
            Effect::ChooseNumberAtRandom { min: 1, max: 3 },
            Effect::Mill {
                player: its_controller(),
                count: Amount::ChosenNumber,
            },
            Effect::ExileFromTopUntil {
                player: its_controller(),
                until: ExileUntil::Matching(different()),
                with_source: false,
            }
            .named("exiled"),
            Effect::CastIfAble {
                less: 0,
                what: Objects::Matching(exiled().any_of(vec![different()])),
                player: its_controller(),
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: false,
                transformed: false,
                face_down: false,
                spell_max_mana_value: None,
                spells: None,
            },
            Effect::PutIntoLibrary {
                what: Objects::Matching(exiled()),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
