use crate::helpers::*;
use crate::ids::SUNFLARE_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sunflare Shaman: {1}{R}, {T}: This creature deals X damage to any target and X damage to itself, where X is the number of Elemental cards in your graveyard.
pub fn card() -> CardDefinition {
    let x = || {
        count(
            ObjectFilter::card_in_graveyard()
                .subtype("Elemental")
                .you_own(),
        )
    };
    CardDefinition::creature(SUNFLARE_SHAMAN, "Sunflare Shaman", "{1}{R}", &["Elemental", "Shaman"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![TargetSpec::any_target()],
                // Rule 120.4a: both at the same time, X fixed first (608.2h).
                Effect::damage_at_once(
                    Objects::This,
                    vec![(DamageTo::Target(0), x()), (DamageTo::Itself, x())],
                ),
            )
            .with_text("{1}{R}, {T}: This creature deals X damage to any target and X damage to itself, where X is the number of Elemental cards in your graveyard."),
        )
}
