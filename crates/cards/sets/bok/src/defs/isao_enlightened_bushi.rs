use crate::helpers::*;
use crate::ids::ISAO_ENLIGHTENED_BUSHI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Isao, Enlightened Bushi: This spell can't be countered.
// Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
// {2}: Regenerate target Samurai.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISAO_ENLIGHTENED_BUSHI,
        "Isao, Enlightened Bushi",
        "{2}{G}",
        &["Human", "Samurai"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::bushido(2))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Samurai"),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{2}: Regenerate target Samurai."),
    )
}
