use crate::helpers::*;
use crate::ids::BEETLE_LEGACY_CRIMINAL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Beetle, Legacy Criminal: Flying
// {1}{U}, Exile this card from your graveyard: Put a +1/+1 counter on target creature. It gains flying until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEETLE_LEGACY_CRIMINAL,
        "Beetle, Legacy Criminal",
        "{3}{U}",
        &["Human", "Rogue", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{1}{U}"), Cost::ExileThis],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    plus_counter(0),
                    Effect::gain_keyword(Objects::Target(0), Flying),
                ]),
            )
        })
        .with_text("{1}{U}, Exile this card from your graveyard: Put a +1/+1 counter on target creature. It gains flying until end of turn. Activate only as a sorcery."),
    )
}
