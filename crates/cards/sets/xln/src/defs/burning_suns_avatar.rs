use crate::ids::BURNING_SUNS_AVATAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Burning Sun's Avatar: When this creature enters, it deals 3 damage to target opponent or planeswalker and 3 damage to up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_SUNS_AVATAR,
        "Burning Sun's Avatar",
        "{3}{R}{R}{R}",
        &["Dinosaur", "Avatar"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Player(ControllerFilter::Opponent),
                    TargetFilter::Object(
                        ObjectFilter::permanent().with_type(CardType::Planeswalker),
                    ),
                ])),
                TargetSpec::creature().optional().separate_word(),
            ],
            Effect::damage_at_once(Objects::This, vec![(DamageTo::Target(0), Amount::Fixed(3)), (DamageTo::Target(1), Amount::Fixed(3))]),
        )
        .with_text("When this creature enters, it deals 3 damage to target opponent or planeswalker and 3 damage to up to one target creature."),
    )
}
