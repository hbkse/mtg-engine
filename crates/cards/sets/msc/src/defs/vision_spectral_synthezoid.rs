use crate::ids::VISION_SPECTRAL_SYNTHEZOID;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Vision, Spectral Synthezoid: Flying
// Once during each of your turns, you may cast a noncreature or Robot spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISION_SPECTRAL_SYNTHEZOID,
        "Vision, Spectral Synthezoid",
        "{6}{U}{U}",
        &["Robot", "Hero"],
        2,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_hand().you_control().any_of(vec![
            ObjectFilter::card_in_hand().not_type(CardType::Creature),
            ObjectFilter::card_in_hand().subtype("Robot"),
        ]),
        cast_only: true,
        free: true,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
