use crate::helpers::*;
use crate::ids::BEASTMASTER_ASCENSION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Beastmaster Ascension: Whenever a creature you control attacks, you may put a quest counter on this enchantment.
// As long as this enchantment has seven or more quest counters on it, creatures you control get +5/+5.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BEASTMASTER_ASCENSION, "Beastmaster Ascension", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control()),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Whenever a creature you control attacks, you may put a quest counter on this enchantment."),
        )
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("quest")),
                },
                n: 7,
            },
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(5),
                toughness: Amount::Fixed(5),
            },
        ))
}
