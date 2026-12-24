use crate::ids::BARBED_FOLIAGE;
use mtg_engine_core::ability::{Ability, Keyword, KeywordAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, DamageTo, Effect, Objects, That};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Barbed Foliage: Whenever a creature attacks you, it loses flanking until end of turn.
// Whenever a creature without flying attacks you, this enchantment deals 1 damage to it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BARBED_FOLIAGE, "Barbed Foliage", "{2}{G}{G}")
        // You, not a planeswalker you control.
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
                vec![],
                Effect::until_end_of_turn(
                    Objects::Triggering,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keyword_abilities: vec![KeywordAbility::Flanking],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Whenever a creature attacks you, it loses flanking until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(
                    ObjectFilter::creature()
                        .without_keyword(Keyword::Flying)
                        .attacking_player(ControllerFilter::You),
                ),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::That(That::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature without flying attacks you, this enchantment deals 1 damage to it."),
        )
}
