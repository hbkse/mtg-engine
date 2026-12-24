use crate::helpers::*;
use crate::ids::DESICCATED_NAGA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Desiccated Naga: {3}{B}: Target opponent loses 2 life and you gain 2 life. Activate only if you control a Liliana planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DESICCATED_NAGA, "Desiccated Naga", "{2}{B}", &["Zombie", "Snake"], 3, 2)
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(control_at_least(planeswalker().subtype("Liliana"), 1)),
            ..ActivatedAbility::new(
                vec![mana("{3}{B}")],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
            )
        })
        .with_text("{3}{B}: Target opponent loses 2 life and you gain 2 life. Activate only if you control a Liliana planeswalker."),
    )
}
