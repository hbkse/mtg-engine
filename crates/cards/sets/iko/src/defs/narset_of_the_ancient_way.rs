use crate::helpers::*;
use crate::ids::NARSET_OF_THE_ANCIENT_WAY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::*;

// Narset of the Ancient Way: +1: You gain 2 life. Add {U}, {R}, or {W}. Spend this mana only to cast a noncreature spell.
// −2: Draw a card, then you may discard a card. When you discard a nonland card this way, Narset deals damage equal to that card's mana value to target creature or planeswalker.
// −6: You get an emblem with "Whenever you cast a noncreature spell, this emblem deals 2 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NARSET_OF_THE_ANCIENT_WAY,
        "Narset of the Ancient Way",
        "{1}{U}{R}{W}",
        "Narset",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::gain_life(2),
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: vec![ManaType::Blue, ManaType::Red, ManaType::White],
                        count: 1,
                    },
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().not_type(CardType::Creature)),
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            ]),
        )
        .with_text("+1: You gain 2 life. Add {U}, {R}, or {W}. Spend this mana only to cast a noncreature spell."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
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
                                filter: ObjectFilter::in_zone(FilterZone::Any)
                                    .not_type(CardType::Land),
                            },
                            Effect::ReflexiveTrigger {
                                targets: vec![TargetSpec::creature_or_planeswalker()],
                                effect: Box::new(Effect::DealDamage {
                                    from: Objects::This,
                                    to: DamageTo::Target(0),
                                    amount: Amount::Quantity {
                                        of: Objects::named("discarded"),
                                        what: Quantity::ManaValue,
                                    },
                                }),
                            },
                        ),
                    ])),
                },
            ]),
        )
        .with_text("−2: Draw a card, then you may discard a card. When you discard a nonland card this way, Narset deals damage equal to that card's mana value to target creature or planeswalker."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::you_cast(noncreature_spell()),
                    vec![TargetSpec::any_target()],
                    Effect::damage(2, 0),
                )
                .with_text("Whenever you cast a noncreature spell, this emblem deals 2 damage to any target.")],
            },
        )
        .with_text("−6: You get an emblem with \"Whenever you cast a noncreature spell, this emblem deals 2 damage to any target.\""),
    )
}
