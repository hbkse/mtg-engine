use crate::helpers::*;
use crate::ids::DOWNDRAFT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, DamageTo, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Downdraft: {G}: Target creature loses flying until end of turn.
// Sacrifice this enchantment: It deals 2 damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DOWNDRAFT, "Downdraft", "{2}{G}")
        .with_ability(
            Ability::activated(
                vec![mana("{G}")],
                vec![TargetSpec::creature()],
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{G}: Target creature loses flying until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::damage(
                    2,
                    DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                ),
            )
            .with_text(
                "Sacrifice this enchantment: It deals 2 damage to each creature with flying.",
            ),
        )
}
