use crate::helpers::*;
use crate::ids::BURNING_PALM_EFREET;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burning Palm Efreet: {1}{R}{R}: This creature deals 2 damage to target creature with flying and that creature loses flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_PALM_EFREET,
        "Burning Palm Efreet",
        "{2}{R}{R}",
        &["Efreet"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}{R}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::seq(vec![
                Effect::damage(2, 0),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{1}{R}{R}: This creature deals 2 damage to target creature with flying and that creature loses flying until end of turn."),
    )
}
