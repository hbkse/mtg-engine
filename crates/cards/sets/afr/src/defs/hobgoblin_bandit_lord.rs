use crate::helpers::mana;
use crate::ids::HOBGOBLIN_BANDIT_LORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hobgoblin Bandit Lord: Other Goblins you control get +1/+1.
// {R}, {T}: This creature deals damage equal to the number of Goblins that entered the battlefield under your control this turn to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOBGOBLIN_BANDIT_LORD, "Hobgoblin Bandit Lord", "{1}{R}{R}", &["Goblin", "Rogue"], 2, 3)
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().subtype("Goblin").you_control().other(),
            1,
            1,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::count_this_turn(EventFilter::enters(
                        ObjectFilter::permanent().subtype("Goblin").you_control(),
                    )),
                },
            )
            .with_text("{R}, {T}: This creature deals damage equal to the number of Goblins that entered the battlefield under your control this turn to any target."),
        )
}
