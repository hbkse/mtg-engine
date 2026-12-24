use crate::helpers::*;
use crate::ids::TYMARET_CHOSEN_FROM_DEATH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tymaret, Chosen from Death: Tymaret's toughness is equal to your devotion to black.
// {1}{B}: Exile up to two target cards from graveyards. You gain 1 life for each creature card exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYMARET_CHOSEN_FROM_DEATH,
        "Tymaret, Chosen from Death",
        "{B}{B}",
        &["Demigod"],
        2,
        0,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .star_pt(false, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Fixed(2),
            toughness: Amount::Devotion(vec![Color::Black]),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())
                .up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                Effect::GainLife {
                    player: mtg_engine_core::effect::PlayerRef::Controller,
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
        .with_text("{1}{B}: Exile up to two target cards from graveyards. You gain 1 life for each creature card exiled this way."),
    )
}
