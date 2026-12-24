use crate::helpers::*;
use crate::ids::ETCHED_SLITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Etched Slith: Menace
// Whenever this creature deals combat damage to a player, put a +1/+1 counter on it. When you do, you may remove a counter from another target permanent or opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ETCHED_SLITH, "Etched Slith", "{1}{B}", &["Phyrexian", "Slith"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This).named("put"),
                    // Rule 603.12: once for each counter put on it this way
                    // (its ruling), the target chosen for each.
                    Effect::Repeat {
                        times: Amount::named("put"),
                        effect: Box::new(Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                                TargetFilter::Object(ObjectFilter::permanent().other()),
                                TargetFilter::Player(ControllerFilter::Opponent),
                            ]))],
                            effect: Box::new(Effect::Optional {
                                effect: Box::new(Effect::RemoveCountersOfAnyKind {
                                    from: Objects::Target(0),
                                    count: Amount::Fixed(1),
                                }),
                            }),
                        }),
                    },
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, put a +1/+1 counter on it. When you do, you may remove a counter from another target permanent or opponent."),
        )
}
