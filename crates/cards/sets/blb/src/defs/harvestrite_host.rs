use crate::ids::HARVESTRITE_HOST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Harvestrite Host: Whenever this creature or another Rabbit you control enters, target creature you control gets +1/+0 until end of turn. Then draw a card if this is the second time this ability has resolved this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARVESTRITE_HOST,
        "Harvestrite Host",
        "{2}{W}",
        &["Rabbit", "Citizen"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            // "This creature" triggers it whatever its creature types.
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Rabbit"),
            ])),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Whenever this creature or another Rabbit you control enters, target creature you control gets +1/+0 until end of turn. Then draw a card if this is the second time this ability has resolved this turn."),
    )
}
