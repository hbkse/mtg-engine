use crate::helpers::*;
use crate::ids::BRAIDED_NET_BRAIDED_QUIPU;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Braided Net: This artifact enters with three net counters on it.
// {T}, Remove a net counter from this artifact: Tap another target nonland permanent. Its activated abilities can't be activated for as long as it remains tapped.
// Craft with artifact {1}{U}
// // Braided Quipu: {3}{U}, {T}: Draw a card for each artifact you control, then put this artifact into its owner's library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BRAIDED_NET_BRAIDED_QUIPU, "Braided Net", "{2}{U}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("net"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("net"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::object(nonland_permanent().other())],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    // Rules 602.5 / 611.2b: mana abilities included, for as
                    // long as it stays tapped.
                    Effect::ForAsLongAs {
                        condition: ForAsLongAs::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().tapped(true),
                        },
                        effect: Box::new(Effect::restrict(
                            Objects::Target(0),
                            Restriction::abilities_cant_be_activated(),
                        )),
                    },
                ]),
            )
            .with_text("{T}, Remove a net counter from this artifact: Tap another target nonland permanent. Its activated abilities can't be activated for as long as it remains tapped."),
        )
        .with_ability(craft_with("artifact", CardType::Artifact, "{1}{U}"))
        .with_back_face(
            CardDefinition::artifact(BRAIDED_NET_BRAIDED_QUIPU, "Braided Quipu", "")
                .with_color_indicator(&[Color::Blue])
                .with_ability(
                    Ability::activated(
                        vec![mana("{3}{U}"), Cost::Tap],
                        vec![],
                        Effect::seq(vec![
                            Effect::DrawCards {
                                player: PlayerRef::Controller,
                                count: artifacts_you_control(),
                            },
                            Effect::PutIntoLibrary {
                                what: Objects::Matching(ObjectFilter::attached_self()),
                                position: LibraryPosition::NthFromTop(3),
                            },
                        ]),
                    )
                    .with_text("{3}{U}, {T}: Draw a card for each artifact you control, then put this artifact into its owner's library third from the top."),
                ),
        )
}
