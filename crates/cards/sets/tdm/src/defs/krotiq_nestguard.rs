use crate::helpers::*;
use crate::ids::KROTIQ_NESTGUARD;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Krotiq Nestguard: Defender
// {2}{G}: This creature can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROTIQ_NESTGUARD,
        "Krotiq Nestguard",
        "{2}{G}",
        &["Insect"],
        4,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                    filter: ObjectFilter::attached_self(),
                }),
            ),
        )
        .with_text("{2}{G}: This creature can attack this turn as though it didn't have defender."),
    )
}
