use crate::helpers::*;
use crate::ids::RESONATING_LUTE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Resonating Lute: Lands you control have "{T}: Add two mana of any one color. Spend this mana only to cast instant and sorcery spells."
// {T}: Draw a card. Activate only if you have seven or more cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RESONATING_LUTE, "Resonating Lute", "{2}{U}{R}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().with_type(Land).you_control(),
            ability: Box::new(Ability::Activated(ActivatedAbility {
                mana_ability: true,
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    Effect::ProduceMana {
                        mana: ManaProduce::Choice {
                            options: Color::ALL
                                .iter()
                                .map(|c| ManaType::from_color(*c))
                                .collect(),
                            count: 2,
                        },
                        restriction: Some(instant_and_sorcery_mana()),
                        rider: None,
                        persistent: false,
                    },
                )
            })),
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_hand().you_control()),
                    n: 7,
                }),
                ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text(
                "{T}: Draw a card. Activate only if you have seven or more cards in your hand.",
            ),
        )
}
