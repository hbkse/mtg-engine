use crate::helpers::*;
use crate::ids::LILYSPLASH_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Lilysplash Mentor: Reach
// {1}{G}{U}: Exile another target creature you control, then return it to the battlefield under its owner's control with a +1/+1 counter on it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILYSPLASH_MENTOR,
        "Lilysplash Mentor",
        "{2}{G}{U}",
        &["Frog", "Druid"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{G}{U}")],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                },
            ]),
        )
        .with_text("{1}{G}{U}: Exile another target creature you control, then return it to the battlefield under its owner's control with a +1/+1 counter on it. Activate only as a sorcery."),
    )
}
