use crate::ids::INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{
    ControllerFilter, FilterZone, ObjectFilter, TargetFilter, TargetSpec,
};

// Invasion of Regatha: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, it deals 4 damage to another target battle or opponent and 1 damage to up to one target creature.
// // Disciples of the Inferno: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// If a noncreature source you control would deal damage to a creature, battle, or opponent, it deals that much damage plus 2 instead.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO,
        "Invasion of Regatha",
        "{2}{R}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Battle)
                            .other(),
                    ),
                    TargetFilter::Player(ControllerFilter::Opponent),
                ])),
                TargetSpec::creature().optional().separate_word(),
            ],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(4)),
                    (DamageTo::Target(1), Amount::Fixed(1)),
                ],
            ),
        )
        .with_text("When this Siege enters, it deals 4 damage to another target battle or opponent and 1 damage to up to one target creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_REGATHA_DISCIPLES_OF_THE_INFERNO,
            "Disciples of the Inferno",
            "",
            &["Human", "Monk"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(Ability::prowess())
        // Rule 614.1a: any creature or battle (whoever controls or
        // protects it), or an opponent.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(
                ObjectFilter::in_zone(FilterZone::Any)
                    .you_control()
                    .not_type(CardType::Creature),
                Some(ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Battle])),
                Some(Who::Opponent),
            ),
            instead: Instead::Plus(Amount::Fixed(2)),
        })),
    )
}
