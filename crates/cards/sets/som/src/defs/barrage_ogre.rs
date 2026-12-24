use crate::ids::BARRAGE_OGRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Barrage Ogre: {T}, Sacrifice an artifact: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARRAGE_OGRE,
        "Barrage Ogre",
        "{3}{R}{R}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{T}, Sacrifice an artifact: This creature deals 2 damage to any target."),
    )
}
