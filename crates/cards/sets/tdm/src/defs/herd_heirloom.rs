use crate::helpers::*;
use crate::ids::HERD_HEIRLOOM;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Herd Heirloom: {T}: Add one mana of any color. Spend this mana only to cast a creature spell.
// {T}: Until end of turn, target creature you control with power 4 or greater gains trample and "Whenever this creature deals combat damage to a player, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HERD_HEIRLOOM, "Herd Heirloom", "{1}{G}")
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(creatures_you_control().min_power(4))],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Trample),
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::triggered(
                            Trigger::deals_damage(
                                ObjectFilter::attached_self(),
                                Some(true),
                                DamageRecipient::Player(Who::Any),
                            ),
                            vec![],
                            Effect::draw(1),
                        )
                        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
                    ),
                ]),
            )
            .with_text("{T}: Until end of turn, target creature you control with power 4 or greater gains trample and \"Whenever this creature deals combat damage to a player, draw a card.\""),
        )
}
