use crate::helpers::*;
use crate::ids::LOBELIA_DEFENDER_OF_BAG_END;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lobelia, Defender of Bag End: When Lobelia enters, look at the top card of each opponent's library and exile those cards face down.
// {T}, Sacrifice an artifact: Choose one —
// • Until end of turn, you may play a card exiled with Lobelia without paying its mana cost.
// • Each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOBELIA_DEFENDER_OF_BAG_END, "Lobelia, Defender of Bag End", "{2}{B}", &["Halfling", "Citizen"], 2, 2)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::EachOpponent,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                // Whoever looked at them may keep looking (ruling).
                Effect::MayLookWhileExiled {
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                },
            ]))
            .with_text("When Lobelia enters, look at the top card of each opponent's library and exile those cards face down."),
        )
        .with_ability(
            // Rule 607.2a: linked to the ability above.
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    // Rule 601.3: any one of them, chosen as it's played.
                    SpellMode::new(
                        vec![],
                        Effect::MayPlay {
                            what: Objects::Matching(
                                ObjectFilter::card_in_exile().exiled_with_source(),
                            ),
                            choose: None,
                            until: PlayUntil::EndOfTurn,
                            free: true,
                            cast_only: false,
                            terms: PlayTerms {
                                up_to: Some(1),
                                ..PlayTerms::default()
                            },
                        },
                    ),
                    SpellMode::new(vec![], drain(2)),
                ],
                ..ActivatedAbility::new(
                    vec![
                        Cost::Tap,
                        Cost::SacrificeMatching(
                            ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .you_control(),
                        ),
                    ],
                    vec![],
                    Effect::seq(vec![]),
                )
            })
            .with_text("{T}, Sacrifice an artifact: Choose one —\n• Until end of turn, you may play a card exiled with Lobelia without paying its mana cost.\n• Each opponent loses 2 life and you gain 2 life."),
        )
}
