use crate::ids::UNPREDICTABLE_CYCLONE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ExileUntil, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Unpredictable Cyclone: If a cycling ability of another nonland card would cause you to draw a card, instead exile cards from the top of your library until you exile a card that shares a card type with the cycled card. You may cast that card without paying its mana cost. Then put the exiled cards that weren't cast this way on the bottom of your library in a random order.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    // The cycled card is `Affected` for what happens instead.
    let shares = || {
        ObjectFilter::in_zone(FilterZone::Any).shares(
            SharedQuality::CardType,
            ObjectFilter::in_zone(FilterZone::Any).affected(),
        )
    };
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::enchantment(UNPREDICTABLE_CYCLONE, "Unpredictable Cyclone", "{3}{R}{R}")
        // Rules 614.1a / 702.29a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: Some(Condition::ResolvingCyclingAbilityOf(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .not_type(CardType::Land)
                        .other(),
                )),
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(shares()),
                    with_source: false,
                }
                .named("exiled"),
                Effect::may_cast(Objects::Matching(exiled().any_of(vec![shares()])), true),
                Effect::PutIntoLibrary {
                    what: Objects::Matching(exiled()),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]))),
        }))
        .with_ability(Ability::cycling("{2}"))
}
