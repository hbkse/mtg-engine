use crate::ids::DRAGON_MAN_REFORMED_ROBOT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dragon Man, Reformed Robot: Flying
// Dragon Man's power is equal to the greatest mana value among noncreature permanents you control and noncreature cards in your graveyard.
// You may cast this card from your graveyard by discarding a card in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_MAN_REFORMED_ROBOT,
        "Dragon Man, Reformed Robot",
        "{2}{W}{U}",
        &["Dragon", "Robot"],
        0,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .star_pt(true, false)
    .with_keywords(&[Keyword::Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::permanent()
                        .not_type(CardType::Creature)
                        .you_control(),
                    ObjectFilter::card_in_graveyard()
                        .not_type(CardType::Creature)
                        .you_own(),
                ])),
                what: Aggregate::GreatestManaValue,
            },
            toughness: Amount::Fixed(5),
        },
    ))
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![Cost::DiscardCard]))
}
