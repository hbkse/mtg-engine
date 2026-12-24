use crate::helpers::*;
use crate::ids::KARNS_SYLEX;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Karn's Sylex: Karn's Sylex enters tapped.
// Players can't pay life to cast spells or to activate abilities that aren't mana abilities.
// {X}, {T}, Exile Karn's Sylex: Destroy each nonland permanent with mana value X or less. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KARNS_SYLEX, "Karn's Sylex", "{3}")
        .legendary()
        .with_ability(Ability::enters_tapped())
        // Rule 119.4b.
        .with_ability(Ability::Static(StaticAbility::players_cant_pay_for_costs(
            true, None, false,
        )))
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Mana(cost("{X}")), Cost::Tap, Cost::ExileThis],
                vec![],
                Effect::Destroy(Objects::Matching(
                    nonland_permanent().max_mana_value_amount(Amount::X),
                )),
            )
            .with_text("{X}, {T}, Exile Karn's Sylex: Destroy each nonland permanent with mana value X or less. Activate only as a sorcery."),
        )
}
