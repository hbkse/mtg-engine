use crate::ids::SWINDLERS_SCHEME;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Swindler's Scheme: Whenever an opponent casts a spell from their hand, you may reveal the top card of your library. If it shares a card type with that spell, counter that spell and that opponent may cast the revealed card without paying its mana cost.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(SWINDLERS_SCHEME, "Swindler's Scheme", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().cast_from_hand()),
            vec![],
            Effect::when(
                // A card to reveal.
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library(),
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()).named("revealed"),
                        Effect::when(
                            // Rule 608.2h: the spell as it is or last existed.
                            Condition::Matches {
                                what: Objects::Triggering,
                                filter: ObjectFilter::in_zone(FilterZone::Any).shares(
                                    SharedQuality::CardType,
                                    ObjectFilter::card_in_library()
                                        .among(Objects::named("revealed")),
                                ),
                            },
                            Effect::seq(vec![
                                Effect::counter(Objects::Triggering),
                                // Rule 608.2g: cast as part of the resolution.
                                Effect::may_cast(Objects::named("revealed"), true)
                                    .cast_by(PlayerRef::Triggering),
                            ]),
                        ),
                    ])),
                },
            ),
        )
        .with_text("Whenever an opponent casts a spell from their hand, you may reveal the top card of your library. If it shares a card type with that spell, counter that spell and that opponent may cast the revealed card without paying its mana cost."),
    )
}
