use crate::helpers::*;
use crate::ids::CALIX_GUIDED_BY_FATE;
use mtg_engine_core::ability::{Ability, CopyExceptions, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Calix, Guided by Fate: Constellation — Whenever Calix or another enchantment you control enters, put a +1/+1 counter on target creature.
// Whenever Calix or an enchanted creature you control deals combat damage to a player, you may create a token that's a copy of a nonlegendary enchantment you control. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALIX_GUIDED_BY_FATE,
        "Calix, Guided by Fate",
        "{1}{G}{W}",
        &["Human", "Druid"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control()
                    .other(),
            ])),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("Constellation — Whenever Calix or another enchantment you control enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature().you_control().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().enchanted(true),
                ]),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            // Rule 603.2h: "do this only once each turn".
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .with_type(CardType::Enchantment)
                            .you_control()
                            .not_supertype(Supertype::Legendary),
                        1,
                    ).named("chosen"),
                    // Ruling: only creating a token uses up the turn's
                    // once; with nothing to copy, nothing is done.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("chosen"),
                            filter: ObjectFilter::permanent(),
                        },
                        Effect::seq(vec![
                            Effect::CreateTokenCopies {
                                attached_to: None,
                                tapped: false,
                                of: Objects::named("chosen"),
                                count: Amount::Fixed(1),
                                extra: vec![],
                                extra_subtypes: vec![],
                                player: None,
                                except: CopyExceptions::default(),
},
                            Effect::DoneOnceThisTurn,
                        ]),
                    ),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever Calix or an enchanted creature you control deals combat damage to a player, you may create a token that's a copy of a nonlegendary enchantment you control. Do this only once each turn."),
    )
}
