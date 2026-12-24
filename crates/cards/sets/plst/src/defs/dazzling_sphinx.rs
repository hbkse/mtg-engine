use crate::helpers::*;
use crate::ids::DAZZLING_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dazzling Sphinx: Flying
// Whenever this creature deals combat damage to a player, that player exiles cards from the top of their library until they exile an instant or sorcery card. You may cast that card without paying its mana cost. Then that player puts the exiled cards that weren't cast this way on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    let instant_or_sorcery =
        || ObjectFilter::card_in_exile().any_type(&[CardType::Instant, CardType::Sorcery]);
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::creature(
        DAZZLING_SPHINX,
        "Dazzling Sphinx",
        "{3}{U}{U}",
        &["Sphinx"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Triggering,
                    until: ExileUntil::Matching(instant_or_sorcery()),
                    with_source: false,
                }
                .named("exiled"),
                // Rule 608.2g: cast while the ability resolves.
                Effect::may_cast(
                    Objects::Matching(instant_or_sorcery().among(Objects::named("exiled"))),
                    true,
                ),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled()),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, that player exiles cards from the top of their library until they exile an instant or sorcery card. You may cast that card without paying its mana cost. Then that player puts the exiled cards that weren't cast this way on the bottom of their library in a random order."),
    )
}
