use crate::ids::LOXODON_ANCHORITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Loxodon Anchorite: {T}: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_ANCHORITE,
        "Loxodon Anchorite",
        "{2}{W}{W}",
        &["Elephant", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text("{T}: Prevent the next 2 damage that would be dealt to any target this turn."),
    )
}
