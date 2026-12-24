use crate::ids::KITSUNE_HEALER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Kitsune Healer: {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// {T}: Prevent all damage that would be dealt to target legendary creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITSUNE_HEALER,
        "Kitsune Healer",
        "{3}{W}",
        &["Fox", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().supertype(Supertype::Legendary),
            )],
            DamageShield::to(DamageTo::Target(0)).effect(),
        )
        .with_text(
            "{T}: Prevent all damage that would be dealt to target legendary creature this turn.",
        ),
    )
}
