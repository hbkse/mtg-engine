use crate::ids::GUARDIAN_NAGA_BANISHING_COILS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guardian Naga: Vigilance
// During your turn, prevent all damage that would be dealt to this creature.
// // Banishing Coils: Exile target artifact or enchantment. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_NAGA_BANISHING_COILS,
        "Guardian Naga",
        "{5}{W}{W}",
        &["Snake"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        },
    ))
    .with_adventure(
        CardDefinition::instant(GUARDIAN_NAGA_BANISHING_COILS, "Banishing Coils", "{2}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Artifact, CardType::Enchantment]),
                )],
                Effect::exile(Objects::Target(0)),
            ),
    )
}
