use crate::ids::POSSIBILITY_STORM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ExileUntil, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, SharedQuality};

// Possibility Storm: Whenever a player casts a spell from their hand, that player exiles it, then exiles cards from the top of their library until they exile a card that shares a card type with it. That player may cast that card without paying its mana cost. Then they put all cards exiled with this enchantment on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    // Rules 608.2h / 113.7a: "shares a card type with it": the spell as it
    // last existed on the stack once it's been exiled (by this ability or
    // another Possibility Storm's), not the card it became (a land card cast
    // face down was a creature spell).
    let shares = || {
        ObjectFilter::in_zone(FilterZone::Any).shares(
            SharedQuality::CardType,
            ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::named("spell"))),
        )
    };
    let exiled_with_this = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::enchantment(POSSIBILITY_STORM, "Possibility Storm", "{3}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().cast_from_hand()),
            vec![],
            Effect::seq(vec![
                Effect::call("spell", Objects::Triggering),
                // Rule 607.2a: exiled with this enchantment.
                Effect::exile(Objects::Triggering).named("exiled"),
                Effect::exiled_with(Objects::named("exiled"), Objects::This),
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Triggering,
                    until: ExileUntil::Matching(shares()),
                    with_source: true,
                }.named("exiled next"),
                // Rule 608.2g: cast while this resolves, by that player.
                Effect::may_cast(
                    Objects::Matching(exiled_with_this().among(Objects::named("exiled next")).any_of(vec![shares()])),
                    true,
                )
                .cast_by(PlayerRef::Triggering),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled_with_this()),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Whenever a player casts a spell from their hand, that player exiles it, then exiles cards from the top of their library until they exile a card that shares a card type with it. That player may cast that card without paying its mana cost. Then they put all cards exiled with this enchantment on the bottom of their library in a random order."),
    )
}
