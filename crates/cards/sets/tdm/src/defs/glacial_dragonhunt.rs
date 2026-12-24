use crate::helpers::*;
use crate::ids::GLACIAL_DRAGONHUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glacial Dragonhunt: Draw a card, then you may discard a card. When you discard a nonland card this way, Glacial Dragonhunt deals 3 damage to target creature.
// Harmonize {4}{U}{R} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLACIAL_DRAGONHUNT, "Glacial Dragonhunt", "{U}{R}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        discard(1).named("discarded"),
                        // Rule 603.12: a reflexive trigger for a nonland card
                        // discarded this way.
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("discarded"),
                                filter: ObjectFilter::in_zone(
                                    mtg_engine_core::target::FilterZone::Any,
                                )
                                .not_type(CardType::Land),
                            },
                            Effect::ReflexiveTrigger {
                                targets: vec![TargetSpec::creature()],
                                effect: Box::new(Effect::DealDamage {
                                    from: Objects::This,
                                    to: DamageTo::Target(0),
                                    amount: Amount::Fixed(3),
                                }),
                            },
                        ),
                    ])),
                },
            ]),
        )
        .with_ability(Ability::harmonize("{4}{U}{R}"))
}
