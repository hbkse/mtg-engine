use crate::helpers::*;
use crate::ids::CHAOS_WAND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chaos Wand: {4}, {T}: Target opponent exiles cards from the top of their library until they exile an instant or sorcery card. You may cast that card without paying its mana cost. Then put the exiled cards that weren't cast this way on the bottom of that library in a random order.
pub fn card() -> CardDefinition {
    let instant_or_sorcery =
        || ObjectFilter::card_in_exile().any_type(&[CardType::Instant, CardType::Sorcery]);
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::artifact(CHAOS_WAND, "Chaos Wand", "{3}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Target(0),
                    until: ExileUntil::Matching(instant_or_sorcery()),
                    with_source: false,
                }.named("exiled"),
                // Rule 608.2g: cast while the ability resolves.
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: Objects::Matching(instant_or_sorcery().among(Objects::named("exiled"))),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled()),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("{4}, {T}: Target opponent exiles cards from the top of their library until they exile an instant or sorcery card. You may cast that card without paying its mana cost. Then put the exiled cards that weren't cast this way on the bottom of that library in a random order."),
    )
}
