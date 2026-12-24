use crate::helpers::*;
use crate::ids::JOLRAEL_VOICE_OF_ZHALFIR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Jolrael, Voice of Zhalfir: At the beginning of combat on your turn, up to one target land you control becomes an X/X green and blue Bird creature with flying and haste until end of turn, where X is the number of cards in your hand. It's still a land.
// Whenever a land creature you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOLRAEL_VOICE_OF_ZHALFIR,
        "Jolrael, Voice of Zhalfir",
        "{2}{G}{U}",
        &["Human", "Druid"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )
            .optional()],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Bird".into()],
                        set_colors: Some(vec![Color::Green, Color::Blue]),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Flying),
                            Ability::Keyword(Keyword::Haste),
                        ],
                        ..Default::default()
                    }),
                ),
                // X is the number of cards in your hand as this resolves.
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    count(ObjectFilter::card_in_hand().you_control()),
                    count(ObjectFilter::card_in_hand().you_control()),
                    true,
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, up to one target land you control becomes an X/X green and blue Bird creature with flying and haste until end of turn, where X is the number of cards in your hand. It's still a land."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .with(Predicate::Type(vec![CardType::Creature]))
                    .you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a land creature you control deals combat damage to a player, draw a card."),
    )
}
