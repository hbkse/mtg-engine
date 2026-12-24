use crate::helpers::*;
use crate::ids::THE_MIND_STONE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// The Mind Stone: Indestructible
// {T}: Add {W}.
// {5}{W}, {T}: Harness The Mind Stone. (Once harnessed, its ∞ ability is active.)
// ∞ — At the beginning of your end step, exile up to one other target nonland permanent you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_MIND_STONE, "The Mind Stone", "{1}{W}")
        .legendary()
        .with_subtypes(&["Infinity", "Stone"])
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated(
                vec![mana("{5}{W}"), Cost::Tap],
                vec![],
                Effect::Harness(Objects::This),
            )
            .with_text("{5}{W}, {T}: Harness The Mind Stone."),
        )
        .with_ability(Ability::infinity(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(nonland_permanent().you_control().other()).optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]),
            )
            .with_text("At the beginning of your end step, exile up to one other target nonland permanent you control, then return that card to the battlefield under its owner's control."),
        ))
}
