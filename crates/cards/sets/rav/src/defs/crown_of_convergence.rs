use crate::helpers::*;
use crate::ids::CROWN_OF_CONVERGENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crown of Convergence: Play with the top card of your library revealed.
// As long as the top card of your library is a creature card, creatures you control that share a color with that card get +1/+1.
// {G}{W}: Put the top card of your library on the bottom of your library.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::artifact(CROWN_OF_CONVERGENCE, "Crown of Convergence", "{2}")
        .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: top(),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            },
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control().shares(
                    SharedQuality::Color,
                    ObjectFilter::card_in_library().you_own().top_of_library(),
                ),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{G}{W}")],
                vec![],
                Effect::PutIntoLibrary {
                    what: top(),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("{G}{W}: Put the top card of your library on the bottom of your library."),
        )
}
