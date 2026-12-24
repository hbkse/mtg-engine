use crate::helpers::*;
use crate::ids::HOUR_OF_DEVASTATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Hour of Devastation: All creatures lose indestructible until end of turn. Hour of Devastation deals 5 damage to each creature and each non-Bolas planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HOUR_OF_DEVASTATION, "Hour of Devastation", "{3}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 613.1f: an ability-removing effect, applied to the
            // creatures there are now (611.2c).
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature()),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_keywords: vec![Keyword::Indestructible],
                    ..Default::default()
                }),
            ),
            // Rule 120.4d: one instruction, all at once.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Each(planeswalker().not_subtype("Bolas")),
                ]),
                amount: Amount::Fixed(5),
            },
        ]),
    )
}
