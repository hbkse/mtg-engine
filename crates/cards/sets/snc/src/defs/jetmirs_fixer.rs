use crate::helpers::*;
use crate::ids::JETMIRS_FIXER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaSpent, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jetmir's Fixer: {R}{G}: This creature gets +1/+1 until end of turn. If mana from a Treasure was spent to activate this ability, put a +1/+1 counter on this creature instead.
pub fn card() -> CardDefinition {
    let treasure_mana = Condition::AmountAtLeast {
        amount: Amount::ManaSpentToActivate(ManaSpent::FromSources(
            ObjectFilter::permanent().subtype("Treasure"),
        )),
        n: 1,
    };
    CardDefinition::creature(
        JETMIRS_FIXER,
        "Jetmir's Fixer",
        "{R}{G}",
        &["Cat", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{G}")],
            vec![],
            Effect::if_else(
                treasure_mana,
                plus_one_counter(Objects::This),
                Effect::pump_self(1, 1),
            ),
        )
        .with_text("{R}{G}: This creature gets +1/+1 until end of turn. If mana from a Treasure was spent to activate this ability, put a +1/+1 counter on this creature instead."),
    )
}
