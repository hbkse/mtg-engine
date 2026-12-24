use crate::helpers::*;
use crate::ids::HATEFLAYER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Hateflayer: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// {2}{R}, {Q}: This creature deals damage equal to its power to any target. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HATEFLAYER, "Hateflayer", "{5}{R}{R}", &["Elemental"], 5, 5)
        .with_keywords(&[Keyword::Wither])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::Untap],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{2}{R}, {Q}: This creature deals damage equal to its power to any target."),
        )
}
