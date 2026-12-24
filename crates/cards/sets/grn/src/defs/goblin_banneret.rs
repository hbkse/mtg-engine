use crate::helpers::*;
use crate::ids::GOBLIN_BANNERET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin Banneret: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BANNERET,
        "Goblin Banneret",
        "{R}",
        &["Goblin", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::mentor())
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
    )
}
