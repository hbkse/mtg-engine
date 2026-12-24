use crate::helpers::*;
use crate::ids::CRIMSON_HELLKITE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Crimson Hellkite: Flying. {X}, {T}: This creature deals X damage to target
// creature. Spend only red mana on X.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMSON_HELLKITE,
        "Crimson Hellkite",
        "{6}{R}{R}{R}",
        &["Dragon"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rules 107.3 / 601.2h.
            x_color: Some(Color::Red.into()),
            ..ActivatedAbility::new(
                vec![mana("{X}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
            )
        })
        .with_text(
            "{X}, {T}: This creature deals X damage to target creature. Spend only red mana on X.",
        ),
    )
}
