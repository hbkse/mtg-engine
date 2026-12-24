use crate::helpers::*;
use crate::ids::YOTIA_DECLARES_WAR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, DamageTo, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yotia Declares War: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I — Create a 0/2 colorless Thopter artifact creature token with flying named Ornithopter.
// II — Tap any number of untapped artifacts you control. When you do, this Saga deals that much damage to target creature or planeswalker.
// III — Up to one target artifact you control becomes an artifact creature with base power and toughness 4/4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(YOTIA_DECLARES_WAR, "Yotia Declares War", "{1}{R}")
        .with_ability(Ability::read_ahead())
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("dmu", token_ids::ORNITHOPTER), 1),
            )
            .with_text("I — Create a 0/2 colorless Thopter artifact creature token with flying named Ornithopter."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::TapAnyNumber {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control()
                            .tapped(false),
                    }.named("tapped"),
                    // "That much": the number tapped, fixed as the reflexive
                    // ability is created (rule 603.12; it triggers even with
                    // none tapped, per the ruling).
                    Effect::SetX(Amount::named("tapped")),
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(creature_or_planeswalker())],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }),
                    },
                ]),
            )
            .with_text("II — Tap any number of untapped artifacts you control. When you do, this Saga deals that much damage to target creature or planeswalker."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )
                .optional()],
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some((4, 4)),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("III — Up to one target artifact you control becomes an artifact creature with base power and toughness 4/4 until end of turn."),
        )
}
