use crate::helpers::*;
use crate::ids::EARTHBLIGHTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Earthblighter: {2}{B}, {T}, Sacrifice a Goblin: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTHBLIGHTER,
        "Earthblighter",
        "{1}{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap, sacrifice_a("Goblin")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{B}, {T}, Sacrifice a Goblin: Destroy target land."),
    )
}
