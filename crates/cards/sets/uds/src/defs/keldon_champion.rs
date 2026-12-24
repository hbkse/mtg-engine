use crate::ids::KELDON_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Keldon Champion: Haste
// Echo {2}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, it deals 3 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELDON_CHAMPION,
        "Keldon Champion",
        "{2}{R}{R}",
        &["Human", "Barbarian"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::echo("{2}{R}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(3, 0),
        )
        .with_text(
            "When this creature enters, it deals 3 damage to target player or planeswalker.",
        ),
    )
}
