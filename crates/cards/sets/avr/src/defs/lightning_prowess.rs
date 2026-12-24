use crate::ids::LIGHTNING_PROWESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lightning Prowess: Enchant creature
// Enchanted creature has haste and "{T}: This creature deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LIGHTNING_PROWESS,
        "Lightning Prowess",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}: This creature deals 1 damage to any target."),
        ),
    }))
}
