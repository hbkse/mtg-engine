use crate::helpers::*;
use crate::ids::GRAVEYARD_TRESPASSER_GRAVEYARD_GLUTTON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Graveyard Trespasser: Ward—Discard a card.
// Whenever this creature enters or attacks, exile up to one target card from a graveyard. If a creature card was exiled this way, each opponent loses 1 life and you gain 1 life.
// Daybound
// // Graveyard Glutton: Ward—Discard a card.
// Whenever this creature enters or attacks, exile up to two target cards from graveyards. For each creature card exiled this way, each opponent loses 1 life and you gain 1 life.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVEYARD_TRESPASSER_GRAVEYARD_GLUTTON, "Graveyard Trespasser", "{2}{B}", &["Human", "Werewolf"], 3, 3)
    .with_ability(Ability::ward_with(ResolutionCost::Discard { count: 1 }, "Discard a card."))
    .with_ability(Ability::triggered(
        Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).up_to(Amount::Fixed(1))],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("exiled"),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                },
                drain(1),
            ),
        ]),
    )
    .with_text("Whenever this creature enters or attacks, exile up to one target card from a graveyard. If a creature card was exiled this way, each opponent loses 1 life and you gain 1 life."))
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(GRAVEYARD_TRESPASSER_GRAVEYARD_GLUTTON, "Graveyard Glutton", "", &["Werewolf"], 4, 4)
        .with_color_indicator(&[Color::Black])
        .with_ability(Ability::ward_with(ResolutionCost::Discard { count: 1 }, "Discard a card."))
        .with_ability(Ability::triggered(
        Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::card_in_exile()
                    .with_type(CardType::Creature)
                    .among(Objects::named("exiled")),
            ),
            what: Aggregate::Count,
        },
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::card_in_exile()
                    .with_type(CardType::Creature)
                    .among(Objects::named("exiled")),
            ),
            what: Aggregate::Count,
        },
            },
        ]),
    )
    .with_text("Whenever this creature enters or attacks, exile up to two target cards from graveyards. For each creature card exiled this way, each opponent loses 1 life and you gain 1 life."))
        .with_ability(Ability::nightbound()),
    )
}
