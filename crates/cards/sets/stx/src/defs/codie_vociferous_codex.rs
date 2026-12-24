use crate::helpers::*;
use crate::ids::CODIE_VOCIFEROUS_CODEX;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Effect, ExileUntil, LibraryPosition, ManaProduce, Objects, PlayTerms, PlayUntil,
    PlayerRef, Quantity,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Codie, Vociferous Codex: You can't cast permanent spells.
// {4}, {T}: Add {W}{U}{B}{R}{G}. When you next cast a spell this turn, exile cards from the top of your library until you exile an instant or sorcery card with lesser mana value. Until end of turn, you may cast that card without paying its mana cost. Put each other card exiled this way on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // The card to cast: an instant or sorcery with lesser mana value than the
    // spell just cast.
    let lesser = || {
        ObjectFilter::card_in_exile()
            .any_type(&[CardType::Instant, CardType::Sorcery])
            .max_mana_value_amount(Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                }),
                -1,
            ))
    };
    CardDefinition::artifact(CODIE_VOCIFEROUS_CODEX, "Codie, Vociferous Codex", "{3}")
        .also_type(CardType::Creature)
        .legendary()
        .with_subtypes(&["Book", "Construct"])
        .with_pt(1, 4)
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().any_type(&CardType::PERMANENT_TYPES),
            casters: Who::You,
        }))
        .with_ability(mana_ability(
            vec![mana("{4}"), Cost::Tap],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::White,
                    ManaType::Blue,
                    ManaType::Black,
                    ManaType::Red,
                    ManaType::Green,
                ])),
                // Rule 603.7a: a delayed triggered ability.
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(ObjectFilter::spell()),
                    effect: Box::new(Effect::seq(vec![
                        Effect::ExileFromTopUntil {
                            player: PlayerRef::Controller,
                            until: ExileUntil::Matching(lesser()),
                            with_source: false,
                        }
                        .named("exiled"),
                        Effect::MayPlay {
                            what: Objects::Matching(lesser().among(Objects::named("exiled"))),
                            choose: None,
                            until: PlayUntil::EndOfTurn,
                            free: true,
                            cast_only: true,
                            terms: PlayTerms::default(),
                        },
                        Effect::PutIntoLibrary {
                            what: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .among(Objects::named("exiled"))
                                    .except(lesser()),
                            ),
                            position: LibraryPosition::BottomInRandomOrder,
                        },
                    ])),
                    targets: vec![],
                    this_turn: true,
                },
            ]),
        ))
}
