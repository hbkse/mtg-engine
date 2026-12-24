use crate::helpers::*;
use crate::ids::ECHO_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Echo Mage: Level up {1}{U} ({1}{U}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 2-3
// 2/4
// {U}{U}, {T}: Copy target instant or sorcery spell. You may choose new targets for the copy.
// LEVEL 4+
// 2/5
// {U}{U}, {T}: Copy target instant or sorcery spell twice. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    let copier = |effect: Effect, text: &str| {
        Ability::activated(
            vec![mana("{U}{U}"), Cost::Tap],
            vec![TargetSpec::object(instant_or_sorcery_spell())],
            effect,
        )
        .with_text(text)
    };
    let once = copier(
        Effect::copy_spell(0),
        "{U}{U}, {T}: Copy target instant or sorcery spell. You may choose new targets for the copy.",
    );
    let twice = copier(
        Effect::copy_spell(0).times(2),
        "{U}{U}, {T}: Copy target instant or sorcery spell twice. You may choose new targets for the copies.",
    );
    CardDefinition::creature(
        ECHO_MAGE,
        "Echo Mage",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(Ability::level_up("{1}{U}"))
    .level_band(2, Some(3), 2, 4, vec![once])
    .level_band(4, None, 2, 5, vec![twice])
}
