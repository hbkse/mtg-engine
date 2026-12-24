use crate::helpers::*;
use crate::ids::LAVABELLY_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lavabelly Sliver: Sliver creatures you control have "When this creature enters, it deals 1 damage to target player or planeswalker and you gain 1 life."
pub fn card() -> CardDefinition {
    let text = "When this creature enters, it deals 1 damage to target player or planeswalker and you gain 1 life.";
    CardDefinition::creature(
        LAVABELLY_SLIVER,
        "Lavabelly Sliver",
        "{1}{R}{W}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(have(
        creatures_you_control().subtype("Sliver"),
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::seq(vec![Effect::damage(1, 0), Effect::gain_life(1)]),
        )
        .with_text(text),
    ))
}
