use crate::helpers::mana;
use crate::ids::BLOODTHIRSTY_BLADE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bloodthirsty Blade: Equipped creature gets +2/+0 and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// {1}: Attach this Equipment to target creature an opponent controls. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLOODTHIRSTY_BLADE, "Bloodthirsty Blade", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::Goaded,
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}")],
                vec![TargetSpec::creature().opponent_controls()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("{1}: Attach this Equipment to target creature an opponent controls. Activate only as a sorcery."),
        )
}
