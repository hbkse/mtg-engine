use crate::ids::GRIMA_SARUMANS_FOOTMAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gríma, Saruman's Footman: Gríma can't be blocked.
// Whenever Gríma deals combat damage to a player, that player exiles cards from the top of their library until they exile an instant or sorcery card. You may cast that card without paying its mana cost. Then that player puts the exiled cards that weren't cast this way on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    let instant_or_sorcery =
        || ObjectFilter::card_in_exile().any_type(&[CardType::Instant, CardType::Sorcery]);
    CardDefinition::creature(GRIMA_SARUMANS_FOOTMAN, "Gríma, Saruman's Footman", "{2}{U}{B}", &["Human", "Advisor"], 1, 4)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }))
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
                        Objects::Matching(
                            instant_or_sorcery().among(Objects::named("exiled")),
                        ),
                        true,
                    ),
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                        ),
                        position: LibraryPosition::BottomInRandomOrder,
                    },
                ]),
            )
            .with_text("Whenever Gríma deals combat damage to a player, that player exiles cards from the top of their library until they exile an instant or sorcery card. You may cast that card without paying its mana cost. Then that player puts the exiled cards that weren't cast this way on the bottom of their library in a random order."),
        )
}
