use crate::ids::BURN_FROM_WITHIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, DamageTo, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burn from Within: Burn from Within deals X damage to any target. If a creature is dealt damage this way, it loses indestructible until end of turn. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    let dealt = || Objects::Matching(ObjectFilter::creature().among(Objects::named("damaged")));
    CardDefinition::sorcery(BURN_FROM_WITHIN, "Burn from Within", "{X}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            }
            .named("damaged"),
            // Rule 613.1f: an ability-removing effect.
            Effect::until_end_of_turn(
                dealt(),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Indestructible],
                    ..Default::default()
                }),
            ),
            Effect::exile_instead_of_dying(dealt()),
        ]),
    )
}
