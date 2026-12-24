use crate::helpers::*;
use crate::ids::TEETHING_WURMLET;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Teething Wurmlet: This creature has deathtouch as long as you control three or more artifacts.
// Whenever an artifact you control enters, you gain 1 life. If this is the first time this ability has resolved this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEETHING_WURMLET, "Teething Wurmlet", "{G}", &["Wurm"], 1, 1)
        .with_ability(Ability::as_long_as(
            control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 3),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::gain_life(1),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::ThisAbilityResolutionsThisTurn,
                            n: 1,
                        },
                        plus_one_counter_on(Objects::This),
                    ),
                ]),
            )
            .with_text("Whenever an artifact you control enters, you gain 1 life. If this is the first time this ability has resolved this turn, put a +1/+1 counter on this creature."),
        )
}
