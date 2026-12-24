use crate::ids::EARTHBIND;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, DamageTo, Effect, Objects,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Earthbind: Enchant creature
// When this Aura enters, if enchanted creature has flying, this Aura deals 2 damage to that creature and this Aura gains "Enchanted creature loses flying."
pub fn card() -> CardDefinition {
    let loses_flying = Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            lose_keywords: vec![Keyword::Flying],
            ..Default::default()
        },
    });
    CardDefinition::aura(EARTHBIND, "Earthbind", "{R}", ObjectFilter::creature())
        .with_ability(
            // Rule 603.4: an intervening "if", checked as it triggers (the
            // Aura enters attached, 303.4f) and as it resolves.
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Matches {
                    what: Objects::Attached,
                    filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
                },
                vec![],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::attached()),
                        amount: Amount::Fixed(2),
                    },
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::GainAbility(Box::new(loses_flying)),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("When this Aura enters, if enchanted creature has flying, this Aura deals 2 damage to that creature and this Aura gains \"Enchanted creature loses flying.\""),
        )
}
