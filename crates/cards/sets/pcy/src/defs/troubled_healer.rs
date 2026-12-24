use crate::ids::TROUBLED_HEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Troubled Healer: Sacrifice a land: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TROUBLED_HEALER, "Troubled Healer", "{2}{W}", &["Human", "Cleric"], 1, 2).with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land).you_control())],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text("Sacrifice a land: Prevent the next 2 damage that would be dealt to any target this turn."),
    )
}
