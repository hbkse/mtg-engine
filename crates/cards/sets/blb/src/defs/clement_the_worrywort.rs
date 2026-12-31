use crate::helpers::*;
use crate::ids::CLEMENT_THE_WORRYWORT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clement, the Worrywort: Vigilance
// Whenever Clement or another creature you control enters, return up to one target creature you control with lesser mana value to its owner's hand.
// Frogs you control have "{T}: Add {G} or {U}. Spend this mana only to cast a creature spell."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEMENT_THE_WORRYWORT,
        "Clement, the Worrywort",
        "{1}{G}{U}",
        &["Frog", "Druid"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            // Rule 603.3d.
            vec![TargetSpec::object(creatures_you_control().max_mana_value_amount(
                Amount::Minus(
                    Box::new(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaValue,
                    }),
                    Box::new(Amount::Fixed(1)),
                ),
            ))
            .optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever Clement or another creature you control enters, return up to one target creature you control with lesser mana value to its owner's hand."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Frog").you_control(),
        ability: Box::new(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: vec![ManaType::Green, ManaType::Blue],
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        })),
    }))
}
