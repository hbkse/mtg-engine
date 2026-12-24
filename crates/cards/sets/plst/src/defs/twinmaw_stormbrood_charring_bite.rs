use crate::ids::TWINMAW_STORMBROOD_CHARRING_BITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Twinmaw Stormbrood: Flying
// When this creature enters, you gain 5 life.
// // Charring Bite: Charring Bite deals 5 damage to target creature without flying. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINMAW_STORMBROOD_CHARRING_BITE,
        "Twinmaw Stormbrood",
        "{5}{W}",
        &["Dragon"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::gain_life(5))
            .with_text("When this creature enters, you gain 5 life."),
    )
    .with_omen(
        CardDefinition::sorcery(TWINMAW_STORMBROOD_CHARRING_BITE, "Charring Bite", "{1}{R}")
            .with_subtypes(&["Omen"])
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::creature().without_keyword(Keyword::Flying),
                )],
                Effect::damage(5, 0),
            ),
    )
}
