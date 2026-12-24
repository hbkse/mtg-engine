use crate::helpers::*;
use crate::ids::RUIN_GHOST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ruin Ghost: {W}, {T}: Exile target land you control, then return it to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUIN_GHOST, "Ruin Ghost", "{1}{W}", &["Spirit"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::put_onto_battlefield(Objects::Target(0)),
            ]),
        )
        .with_text("{W}, {T}: Exile target land you control, then return it to the battlefield under your control."),
    )
}
