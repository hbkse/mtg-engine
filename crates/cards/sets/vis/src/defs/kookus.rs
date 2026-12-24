use crate::helpers::*;
use crate::ids::KOOKUS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kookus: Trample
// At the beginning of your upkeep, if you don't control a creature named Keeper of Kookus, this creature deals 3 damage to you and attacks this turn if able.
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOOKUS, "Kookus", "{3}{R}{R}", &["Djinn"], 3, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::Not(Box::new(one_exists(
                    ObjectFilter::creature()
                        .named("Keeper of Kookus")
                        .you_control(),
                ))),
                vec![],
                Effect::seq(vec![
                    Effect::damage(3, DamageTo::Players(PlayerRef::Controller)),
                    Effect::restrict(Objects::This, Restriction::attacks_this_turn_if_able()),
                ]),
            )
            .with_text("At the beginning of your upkeep, if you don't control a creature named Keeper of Kookus, this creature deals 3 damage to you and attacks this turn if able."),
        )
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
        )
}
