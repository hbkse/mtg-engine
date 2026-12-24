use crate::helpers::*;
use crate::ids::CACTUS_PRESERVE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CharacteristicChanges, Effect, ManaProduce, Objects,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cactus Preserve: This land enters tapped.
// {T}: Add one mana of any type that a land you control could produce.
// {3}: Until end of turn, this land becomes an X/X green Plant creature with reach, where X is the greatest mana value among your commanders. It's still a land.
pub fn card() -> CardDefinition {
    // Rule 903.3: "your commanders" are your deck's, wherever they are and
    // whoever controls them (the ruling); outside a Commander game there
    // are none, and X is 0.
    let x = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).commander().you_own()),
        what: Aggregate::GreatestManaValue,
    };
    CardDefinition::land(CACTUS_PRESERVE, "Cactus Preserve")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::could_produce(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                    false,
                )),
            )
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Plant".into()],
                            set_colors: Some(vec![Color::Green]),
                            add_abilities: vec![Ability::Keyword(Reach)],
                            ..Default::default()
                        }),
                    ),
                    Effect::set_base_power_toughness(Objects::This, x(), x(), true),
                ]),
            )
            .with_text("{3}: Until end of turn, this land becomes an X/X green Plant creature with reach, where X is the greatest mana value among your commanders. It's still a land."),
        )
}
